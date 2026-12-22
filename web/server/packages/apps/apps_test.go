package apps_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/apps"
	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
	"wharf/volumes"
)

type fixedMounts struct {
	paths []string
}

func (mounts fixedMounts) NetworkMounts() []string {
	return mounts.paths
}

type noSpace struct{}

func (noSpace) SpaceOf(path string) *volumes.Space {
	return nil
}

type rig struct {
	board  apps.AppBoard
	drive  string
	view   string
	people string
	folder string
}

func newRig(t *testing.T, listen string) rig {
	root := t.TempDir()
	drive, view, people := filepath.Join(root, "drive"), filepath.Join(root, "view"), filepath.Join(root, "people")
	for _, path := range []string{drive, view, people} {
		testkit.NewCheck(t).NoError(os.Mkdir(path, 0o700))
	}
	folder := t.TempDir()
	text := `{"s3_listen":"LISTEN","shared_drives":[{"path":"DRIVE","access":"read-write"},{"path":"VIEW","access":"read-only"},{"path":"PEOPLE","access":"read-write"},{"path":"/nowhere","access":"read-write"}],"people":{"drives":["PEOPLE"]}}`
	text = strings.NewReplacer("LISTEN", listen, "DRIVE", drive, "VIEW", view, "PEOPLE", people).Replace(text)
	file := filepath.Join(folder, "server.json")
	testkit.NewCheck(t).NoError(os.WriteFile(file, []byte(text), 0o600))
	found, err := settings.Load(file)
	testkit.NewCheck(t).NoError(err)
	list := volumes.NewVolumeList(fixedMounts{paths: []string{drive, view, people}}, noSpace{}, time.Second)
	return rig{board: apps.NewAppBoard(found, list), drive: drive, view: view, people: people, folder: folder}
}

func (set rig) key(path string) string {
	return drives.DriveKey{}.Of(path)
}

func (set rig) add(t *testing.T, name string) apps.AppKeyView {
	key, err := set.board.Add(name, set.key(set.drive), nil)
	testkit.NewCheck(t).NoError(err)
	return key
}

func (set rig) report(t *testing.T) apps.AppReport {
	report, err := set.board.Report()
	testkit.NewCheck(t).NoError(err)
	return report
}

func kindOf(err error) string {
	var bad *problem.BadRequest
	var missing *problem.NotFound
	var clash *problem.Conflict
	var refused *problem.Forbidden
	var unreadable *problem.Unreadable
	var unopened *problem.Unopened
	switch {
	case errors.As(err, &bad):
		return "bad"
	case errors.As(err, &missing):
		return "missing"
	case errors.As(err, &clash):
		return "clash"
	case errors.As(err, &refused):
		return "refused"
	case errors.As(err, &unreadable):
		return "unreadable"
	case errors.As(err, &unopened):
		return "unopened"
	}
	return "none"
}

func TestANewAppGetsAFolderAndAKey(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	key := set.add(t, "photos")
	check.True(len(key.AccessKey) == 20 && strings.HasPrefix(key.AccessKey, "WH") && len(key.SecretKey) == 64)
	info, err := os.Stat(filepath.Join(set.drive, "Apps", "photos"))
	check.NoError(err)
	check.True(info.IsDir())
	saved, err := os.ReadFile(filepath.Join(set.folder, "apps.json"))
	check.NoError(err)
	check.True(strings.Contains(string(saved), `"allow": []`))
}

func TestTheReportListsAppsAndDrivesForApps(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	set.add(t, "photos")
	report := set.report(t)
	check.Equal("http://127.0.0.1:9000", report.Address)
	check.True(report.Port == 9000 && len(report.Drives) == 1)
	check.Equal(set.key(set.drive), report.Drives[0].Id)
	check.Equal("drive", report.Drives[0].Name)
	app := report.Apps[0]
	check.True(app.Connected && app.Writable && len(app.Keys) == 0 && len(app.Allow) == 0)
	check.Equal(set.key(set.drive), app.Drive)
}

func TestTheAddressForAppsFollowsTheListenSetting(t *testing.T) {
	check := testkit.NewCheck(t)
	check.Equal("http://name-of-this-server:9100", newRig(t, "0.0.0.0:9100").report(t).Address)
	check.Equal("http://192.168.1.5:9200", newRig(t, "192.168.1.5:9200").report(t).Address)
	check.Equal("http://127.0.0.1:9000", newRig(t, "somewhere").report(t).Address)
}

func TestAnAppOnADriveThatIsAwayIsNotConnected(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	text := `{"apps":[{"name":"old","drive":"/gone","access_key":"a","secret_key":"b"}]}`
	check.NoError(os.WriteFile(filepath.Join(set.folder, "apps.json"), []byte(text), 0o600))
	app := set.report(t).Apps[0]
	check.True(!app.Connected && !app.Writable && app.Allow != nil)
}

func TestAnAppIsRefusedOnTheWrongDrive(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	for drive, kind := range map[string]string{"0123456789abcdef": "missing", set.key("/nowhere"): "missing", set.key(set.view): "refused", set.key(set.people): "clash"} {
		_, err := set.board.Add("photos", drive, nil)
		check.Equal(kind, kindOf(err))
	}
}

func TestBadAppRequestsAreRefused(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	_, addressProblem := set.board.Add("photos", set.key(set.drive), []string{"my-laptop"})
	_, widthProblem := set.board.Add("photos", set.key(set.drive), []string{"10.0.0.0/33"})
	_, wordProblem := set.board.Add("photos", set.key(set.drive), []string{"10.0.0.0/x"})
	check.Equal("bad", kindOf(addressProblem))
	check.Equal("bad", kindOf(widthProblem))
	check.Equal("bad", kindOf(wordProblem))
	for _, name := range []string{"ab", "Photos", "-photos", "con", "../Vaults", strings.Repeat("a", 33)} {
		_, err := set.board.Add(name, set.key(set.drive), nil)
		check.Equal("bad", kindOf(err))
	}
	check.True(len(set.report(t).Apps) == 0)
}

func TestTheNameOfAnAppIsUsedOnce(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	set.add(t, "photos")
	_, err := set.board.Add("photos", set.key(set.drive), nil)
	check.Equal("clash", kindOf(err))
}

func TestAFolderWithFilesIsNotGivenToANewApp(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	folder := filepath.Join(set.drive, "Apps", "photos")
	check.NoError(os.MkdirAll(folder, 0o700))
	check.NoError(os.WriteFile(filepath.Join(folder, "old.txt"), []byte("old"), 0o600))
	_, err := set.board.Add("photos", set.key(set.drive), nil)
	check.Equal("clash", kindOf(err))
	check.True(len(set.report(t).Apps) == 0)
}

func TestAnEmptyFolderIsGivenToANewApp(t *testing.T) {
	set := newRig(t, "")
	testkit.NewCheck(t).NoError(os.MkdirAll(filepath.Join(set.drive, "Apps", "photos"), 0o700))
	set.add(t, "photos")
}

func TestALinkIsNotGivenToANewApp(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	check.NoError(os.MkdirAll(filepath.Join(set.drive, "Apps"), 0o700))
	check.NoError(os.Symlink(t.TempDir(), filepath.Join(set.drive, "Apps", "photos")))
	_, err := set.board.Add("photos", set.key(set.drive), nil)
	check.Equal("clash", kindOf(err))
}

func TestAFolderThatCannotBeMadeOrReadStopsTheApp(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	check.NoError(os.WriteFile(filepath.Join(set.drive, "Apps"), []byte("file"), 0o600))
	_, blocked := set.board.Add("photos", set.key(set.drive), nil)
	check.Equal("unreadable", kindOf(blocked))
	check.NoError(os.Remove(filepath.Join(set.drive, "Apps")))
	closed := filepath.Join(set.drive, "Apps", "photos")
	check.NoError(os.MkdirAll(closed, 0o700))
	check.NoError(os.Chmod(closed, 0))
	t.Cleanup(func() { os.Chmod(closed, 0o700) })
	_, unread := set.board.Add("photos", set.key(set.drive), nil)
	check.Equal("unreadable", kindOf(unread))
}

func TestANewKeyReplacesTheOldOne(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	old := set.add(t, "photos")
	renewed, err := set.board.RenewKey("photos")
	check.NoError(err)
	check.True(renewed.SecretKey != old.SecretKey)
	check.Equal(renewed.AccessKey, set.report(t).Apps[0].AccessKey)
	_, missing := set.board.RenewKey("other")
	check.Equal("missing", kindOf(missing))
}

func TestLimitedKeys(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	set.add(t, "photos")
	key, err := set.board.AddKey("photos", "backup", apps.KeyLimit{Prefix: "one/", ReadOnly: true})
	check.NoError(err)
	check.Equal("backup", key.KeyName)
	check.Equal("one/", key.Prefix)
	shown := set.report(t).Apps[0].Keys[0]
	check.True(shown.ReadOnly && shown.AccessKey == key.AccessKey)
	for name, kind := range map[string]string{"backup": "clash", "photos": "clash", "a b": "bad"} {
		_, problemOf := set.board.AddKey("photos", name, apps.KeyLimit{})
		check.Equal(kind, kindOf(problemOf))
	}
	_, missingApp := set.board.AddKey("other", "backup", apps.KeyLimit{})
	check.Equal("missing", kindOf(missingApp))
	for _, prefix := range []string{"/one", "../one", "a/./b", `a\b`, strings.Repeat("a", 513)} {
		_, problemOf := set.board.AddKey("photos", "more", apps.KeyLimit{Prefix: prefix})
		check.Equal("bad", kindOf(problemOf))
	}
	_, noApp := set.board.RemoveKey("other", "backup")
	_, noKey := set.board.RemoveKey("photos", "other")
	check.Equal("missing", kindOf(noApp))
	check.Equal("missing", kindOf(noKey))
	report, err := set.board.RemoveKey("photos", "backup")
	check.NoError(err)
	check.True(len(report.Apps[0].Keys) == 0)
}

func TestLimitsAndAddresses(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	set.add(t, "photos")
	ten, twenty, minus := int64(10), int64(20), int64(-1)
	report, err := set.board.SetLimits("photos", &ten, &twenty)
	check.NoError(err)
	check.True(*report.Apps[0].FileBytes == 10 && *report.Apps[0].SpaceBytes == 20)
	report, err = set.board.SetAllow("photos", []string{"10.42.0.0/16", " 192.168.1.5 ", "192.168.1.77/24", "::1"})
	check.NoError(err)
	check.Equal("10.42.0.0/16 192.168.1.5/32 192.168.1.77/24 ::1/128", strings.Join(report.Apps[0].Allow, " "))
	report, err = set.board.SetAllow("photos", nil)
	check.NoError(err)
	check.True(len(report.Apps[0].Allow) == 0)
	_, err = set.board.SetAllow("photos", nil)
	check.NoError(err)
	_, badAddress := set.board.SetAllow("photos", []string{"nope"})
	_, missingAllow := set.board.SetAllow("other", nil)
	_, missingLimits := set.board.SetLimits("other", nil, nil)
	_, badFile := set.board.SetLimits("photos", &minus, nil)
	_, badSpace := set.board.SetLimits("photos", nil, &minus)
	check.Equal("unopened", kindOf(badFile))
	check.Equal("unopened", kindOf(badSpace))
	check.Equal("bad", kindOf(badAddress))
	check.Equal("missing", kindOf(missingAllow))
	check.Equal("missing", kindOf(missingLimits))
}

func TestARemovedAppLeavesItsFiles(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	set.add(t, "photos")
	report, err := set.board.Remove("photos")
	check.NoError(err)
	check.True(len(report.Apps) == 0)
	_, err = os.Stat(filepath.Join(set.drive, "Apps", "photos"))
	check.NoError(err)
	_, missing := set.board.Remove("photos")
	check.Equal("missing", kindOf(missing))
}

func TestABrokenAppsFileIsReported(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	check.NoError(os.WriteFile(filepath.Join(set.folder, "apps.json"), []byte("{"), 0o600))
	_, report := set.board.Report()
	_, renew := set.board.RenewKey("photos")
	check.Equal("unreadable", kindOf(report))
	check.Equal("unreadable", kindOf(renew))
}

func TestAnAppsFileThatCannotBeWrittenIsReported(t *testing.T) {
	check := testkit.NewCheck(t)
	set := newRig(t, "")
	check.NoError(os.Chmod(set.folder, 0o500))
	t.Cleanup(func() { os.Chmod(set.folder, 0o700) })
	_, err := set.board.Add("photos", set.key(set.drive), nil)
	check.Equal("unreadable", kindOf(err))
}

func TestTheBoardOpensFromTheSettings(t *testing.T) {
	folder := t.TempDir()
	file := filepath.Join(folder, "server.json")
	testkit.NewCheck(t).NoError(os.WriteFile(file, []byte(`{}`), 0o600))
	t.Setenv("WHARF_CONFIG", file)
	board, err := apps.OpenAppBoard()
	testkit.NewCheck(t).NoError(err)
	report, err := board.Report()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(report.Apps) == 0)
}

func TestTheGroupOnADriveIsNamed(t *testing.T) {
	book := apps.AppBook{Apps: []apps.App{{Name: "photos", Drive: "/a"}}}
	testkit.NewCheck(t).Equal("photos", book.GroupOn("/a"))
	testkit.NewCheck(t).Equal("", book.GroupOn("/b"))
}
