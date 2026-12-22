package mirrors_test

import (
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/buckets"
	"wharf/drives"
	"wharf/mirrors"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
)

type fakeStorage struct {
	objects map[string]string
	made    map[string]bool
	refuse  string
}

func (storage *fakeStorage) ServeHTTP(writer http.ResponseWriter, request *http.Request) {
	bucket, key, _ := strings.Cut(strings.TrimPrefix(request.URL.Path, "/"), "/")
	kind := map[bool]string{true: "bucket", false: "object"}[key == ""]
	answers := map[string]func(){
		"HEAD bucket": func() { writer.WriteHeader(map[bool]int{true: 200, false: 404}[storage.made[bucket]]) },
		"PUT bucket":  func() { storage.made[bucket] = true },
		"GET bucket":  func() { writer.Write([]byte(storage.listing())) },
		"GET object":  func() { storage.read(writer, key) },
		"PUT object": func() {
			data, _ := io.ReadAll(request.Body)
			storage.objects[key] = string(data)
		},
	}
	action := request.Method + " " + kind
	answers["refused"] = func() { writer.WriteHeader(403) }
	answers[map[bool]string{true: "refused", false: action}[storage.refuse == action]]()
}

func (storage *fakeStorage) listing() string {
	return "<ListBucketResult>" + strings.Repeat("<Contents><Key>a</Key></Contents>", len(storage.objects)) + "</ListBucketResult>"
}

func (storage *fakeStorage) read(writer http.ResponseWriter, key string) {
	text, found := storage.objects[key]
	answers := map[bool]func(){
		true:  func() { writer.Write([]byte(text)) },
		false: func() { writer.WriteHeader(404); writer.Write([]byte("<Error><Code>NoSuchKey</Code></Error>")) },
	}
	answers[found]()
}

type mirrorSetup struct {
	board   mirrors.MirrorBoard
	storage *fakeStorage
	drive   string
	other   string
	folder  string
	address string
}

func newSetup(t *testing.T) mirrorSetup {
	storage := &fakeStorage{objects: map[string]string{}, made: map[string]bool{"photos": true, "music": true}}
	server := httptest.NewServer(storage)
	t.Cleanup(server.Close)
	root, _ := filepath.EvalSymlinks(t.TempDir())
	folder, _ := filepath.EvalSymlinks(t.TempDir())
	drive := filepath.Join(root, "Docs")
	other := filepath.Join(root, "Media")
	os.Mkdir(drive, 0o755)
	os.Mkdir(other, 0o755)
	credentials := filepath.Join(folder, "credentials")
	os.WriteFile(credentials, []byte("[lab]\naws_access_key_id = A\naws_secret_access_key = B\n"), 0o600)
	found := settings.ServerSettings{
		Folder: folder,
		SharedDrives: []settings.SharedDrive{
			{Path: drive, Access: "read-write"}, {Path: other, Access: "read-write"},
			{Path: filepath.Join(root, "gone"), Access: "read-write"}, {Path: root, Access: "read-write"},
		},
		Buckets: []settings.ConnectedBucket{
			{Id: "p", Name: "Backup", Endpoint: server.URL, Region: "us-east-1", Bucket: "photos", Profile: "lab"},
			{Id: "m", Name: "Music", Endpoint: server.URL, Region: "us-east-1", Bucket: "music", Profile: "lab"},
			{Id: "n", Name: "New", Endpoint: server.URL, Region: "us-east-1", Bucket: "fresh", Profile: "lab"},
			{Id: "k", Name: "Keyless", Endpoint: server.URL, Region: "us-east-1", Bucket: "photos", Profile: "none"},
		},
	}
	board := buckets.NewBucketBoard(found, buckets.AwsFiles{Credentials: credentials}, nil)
	return mirrorSetup{board: mirrors.NewMirrorBoard(found, []string{root}, board), storage: storage, drive: drive, other: other, folder: folder, address: server.URL}
}

func (setup mirrorSetup) pairFolder(id string) string {
	return filepath.Join(setup.folder, "server-mirrors", "pairs", id)
}

func (setup mirrorSetup) writePairs(text string) {
	os.MkdirAll(filepath.Join(setup.folder, "server-mirrors"), 0o700)
	os.WriteFile(filepath.Join(setup.folder, "server-mirrors", "pairs.json"), []byte(text), 0o600)
}

func keyOf(path string) string {
	return drives.DriveKey{}.Of(path)
}

func (setup mirrorSetup) mirrored(t *testing.T) {
	testkit.NewCheck(t).NoError(setup.board.Add(keyOf(setup.drive), "bucket-p"))
}

func refusal(err error) string {
	var refused *problem.BadRequest
	return map[bool]func() string{true: func() string { return refused.Message }, false: func() string { return "" }}[errors.As(err, &refused)]()
}

func TestThereAreNoMirrorsAtTheStart(t *testing.T) {
	list, err := newSetup(t).board.List()
	testkit.NewCheck(t).True(err == nil && list.Mirrors != nil && len(list.Mirrors) == 0)
}

func TestAMirrorNamesItsDriveAndBucket(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	list, err := setup.board.List()
	testkit.NewCheck(t).NoError(err)
	view := list.Mirrors[0]
	testkit.NewCheck(t).Equal("pair-1 Docs bucket-p Backup starting", strings.Join([]string{view.Id, view.DriveName, view.BucketId, view.BucketName, view.State}, " "))
	testkit.NewCheck(t).Equal(keyOf(setup.drive), view.DriveId)
	testkit.NewCheck(t).Equal(setup.drive, view.DrivePath)
	testkit.NewCheck(t).Equal("photos at "+setup.address, view.BucketText)
	testkit.NewCheck(t).True(view.Problems != nil && view.Clashes != nil && !view.Paused)
}

func TestTheDriveAndTheBucketGetTheSameMark(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	mark, err := os.ReadFile(filepath.Join(setup.drive, ".wharf-drive"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(mark) == 33)
	testkit.NewCheck(t).Equal(string(mark), setup.storage.objects[".wharf-drive"])
}

func TestThePairFileKeepsTheRustShape(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	text, _ := os.ReadFile(filepath.Join(setup.folder, "server-mirrors", "pairs.json"))
	testkit.NewCheck(t).True(strings.Contains(string(text), `"version": 1`) && strings.Contains(string(text), `"volume_id": null`))
	testkit.NewCheck(t).True(strings.Contains(string(text), `"extra_ignored": []`) && strings.Contains(string(text), `"check_minutes": 5`))
}

func TestANewBucketIsMade(t *testing.T) {
	setup := newSetup(t)
	testkit.NewCheck(t).NoError(setup.board.Add(keyOf(setup.drive), "bucket-n"))
	testkit.NewCheck(t).True(setup.storage.made["fresh"])
}

func TestABucketThatCannotBeMadeIsSaid(t *testing.T) {
	setup := newSetup(t)
	setup.storage.refuse = "PUT bucket"
	var refused *problem.BadGateway
	testkit.NewCheck(t).True(errors.As(setup.board.Add(keyOf(setup.drive), "bucket-n"), &refused))
}

func TestTheSameDriveMayUseItsBucketAgain(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	testkit.NewCheck(t).NoError(setup.board.Remove("pair-1"))
	setup.mirrored(t)
}

func TestABucketOfAnotherDriveIsRefused(t *testing.T) {
	setup := newSetup(t)
	setup.storage.objects[".wharf-drive"] = "another\n"
	testkit.NewCheck(t).Equal("the bucket photos belongs to another drive; Wharf will not change it", refusal(setup.board.Add(keyOf(setup.drive), "bucket-p")))
	list, _ := setup.board.List()
	testkit.NewCheck(t).True(len(list.Mirrors) == 0)
}

func TestABucketWithFilesIsRefused(t *testing.T) {
	setup := newSetup(t)
	setup.storage.objects["a.txt"] = "a"
	testkit.NewCheck(t).True(strings.Contains(refusal(setup.board.Add(keyOf(setup.drive), "bucket-p")), "already holds files"))
}

func TestAStorageThatRefusesIsSaid(t *testing.T) {
	setup := newSetup(t)
	var refused *problem.BadGateway
	setup.storage.refuse = "HEAD bucket"
	state := setup.board.Add(keyOf(setup.drive), "bucket-p")
	setup.storage.refuse = "GET object"
	read := setup.board.Add(keyOf(setup.drive), "bucket-p")
	setup.storage.refuse = "GET bucket"
	list := setup.board.Add(keyOf(setup.drive), "bucket-p")
	setup.storage.refuse = "PUT object"
	write := setup.board.Add(keyOf(setup.drive), "bucket-p")
	testkit.NewCheck(t).True(errors.As(state, &refused) && errors.As(read, &refused) && errors.As(list, &refused) && errors.As(write, &refused))
}

func TestABucketOrADriveHasOneMirror(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	testkit.NewCheck(t).Equal("the bucket photos is already synced with another drive", refusal(setup.board.Add(keyOf(setup.other), "bucket-p")))
	testkit.NewCheck(t).True(strings.HasSuffix(refusal(setup.board.Add(keyOf(setup.drive), "bucket-m")), "is already synced with a bucket"))
	testkit.NewCheck(t).True(strings.HasSuffix(refusal(setup.board.Add(keyOf(filepath.Dir(setup.drive)), "bucket-m")), "is already synced with a bucket"))
}

func TestASecondMirrorGetsTheNextId(t *testing.T) {
	setup := newSetup(t)
	setup.writePairs(`{"version":1,"pairs":[{"id":"pair-2","drive":"/far/a","bucket":"x"},{"id":"pair-1","drive":"/far/b","bucket":"y"}]}`)
	setup.mirrored(t)
	list, _ := setup.board.List()
	testkit.NewCheck(t).Equal("pair-1 pair-2 pair-3", list.Mirrors[0].Id+" "+list.Mirrors[1].Id+" "+list.Mirrors[2].Id)
	testkit.NewCheck(t).Equal("/far/b", list.Mirrors[0].DriveName)
	testkit.NewCheck(t).Equal(" y", list.Mirrors[0].BucketId+" "+list.Mirrors[0].BucketName)
}

func TestAMirrorNeedsAKnownDriveBucketAndProfile(t *testing.T) {
	setup := newSetup(t)
	var missing *problem.NotFound
	testkit.NewCheck(t).True(errors.As(setup.board.Add("0000000000000000", "bucket-p"), &missing))
	testkit.NewCheck(t).True(errors.As(setup.board.Add(keyOf(setup.drive), "bucket-zz"), &missing))
	testkit.NewCheck(t).True(strings.HasPrefix(refusal(setup.board.Add(keyOf(setup.drive), "bucket-k")), `the AWS profile "none" is not in`))
	gone := filepath.Join(filepath.Dir(setup.drive), "gone")
	testkit.NewCheck(t).Equal("the drive "+gone+" is not connected", refusal(setup.board.Add(keyOf(gone), "bucket-p")))
	os.WriteFile(gone, nil, 0o600)
	testkit.NewCheck(t).Equal("the drive "+gone+" is not connected", refusal(setup.board.Add(keyOf(gone), "bucket-p")))
}

func TestAReadOnlyDriveIsRefused(t *testing.T) {
	setup := newSetup(t)
	os.Chmod(setup.drive, 0o500)
	t.Cleanup(func() { os.Chmod(setup.drive, 0o700) })
	testkit.NewCheck(t).True(strings.HasPrefix(refusal(setup.board.Add(keyOf(setup.drive), "bucket-p")), "Wharf cannot write to the drive"))
}

func TestStoppingAMirrorClearsItsFolder(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	testkit.NewCheck(t).NoError(setup.board.Ask("pair-1", mirrors.Wishes{}.Sync()))
	testkit.NewCheck(t).NoError(setup.board.Remove("pair-1"))
	_, err := os.Stat(setup.pairFolder("pair-1"))
	testkit.NewCheck(t).True(errors.Is(err, os.ErrNotExist))
}

func TestPausingAMirrorIsKept(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	testkit.NewCheck(t).NoError(setup.board.Pause("pair-1", true))
	list, _ := setup.board.List()
	testkit.NewCheck(t).True(list.Mirrors[0].Paused && list.Mirrors[0].State == "paused")
	testkit.NewCheck(t).NoError(setup.board.Pause("pair-1", false))
	list, _ = setup.board.List()
	testkit.NewCheck(t).True(!list.Mirrors[0].Paused && list.Mirrors[0].State == "starting")
}

func TestAWishIsTakenOnce(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	wishes := mirrors.NewWishes(setup.pairFolder("pair-1"))
	testkit.NewCheck(t).NoError(setup.board.Ask("pair-1", wishes.AllowDeletes()))
	testkit.NewCheck(t).True(wishes.Take(wishes.AllowDeletes()) && !wishes.Take(wishes.AllowDeletes()) && !wishes.Take(wishes.UseDrive()))
}

func TestAnUnknownMirrorIsNotFound(t *testing.T) {
	setup := newSetup(t)
	var missing *problem.NotFound
	testkit.NewCheck(t).True(errors.As(setup.board.Remove("../x"), &missing) && errors.As(setup.board.Pause("pair-9", true), &missing) && errors.As(setup.board.Ask("pair-9", "sync"), &missing))
}

func TestBrokenMirrorSettingsAreSaid(t *testing.T) {
	setup := newSetup(t)
	setup.writePairs(`{`)
	_, broken := setup.board.List()
	testkit.NewCheck(t).True(strings.HasPrefix(refusal(broken), "could not read or write the Wharf settings: "))
	testkit.NewCheck(t).True(strings.HasPrefix(refusal(setup.board.Remove("pair-1")), "could not read or write the Wharf settings: "))
	setup.writePairs(`{"version":2,"pairs":[]}`)
	_, newer := setup.board.List()
	testkit.NewCheck(t).True(strings.HasSuffix(refusal(newer), "has version 2, which this Wharf does not know"))
}

func TestAWishThatCannotBeKeptIsSaid(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	os.WriteFile(filepath.Join(setup.folder, "server-mirrors", "pairs"), nil, 0o600)
	testkit.NewCheck(t).True(refusal(setup.board.Ask("pair-1", "sync")) != "")
}

func TestAStatusIsReadBack(t *testing.T) {
	setup := newSetup(t)
	setup.mirrored(t)
	seconds := int64(5)
	file := mirrors.NewStatusFile(setup.pairFolder("pair-1"))
	testkit.NewCheck(t).NoError(file.Write(mirrors.MirrorStatus{State: "syncing", LastSyncedSeconds: &seconds, Summary: mirrors.MirrorSummary{Uploaded: 3}}))
	testkit.NewCheck(t).NoError(setup.board.Pause("pair-1", true))
	list, _ := setup.board.List()
	testkit.NewCheck(t).True(list.Mirrors[0].State == "syncing" && list.Mirrors[0].Uploaded == 3 && *list.Mirrors[0].LastSyncedSeconds == 5)
}

func TestTheBoardOpensFromTheEnvironment(t *testing.T) {
	folder := t.TempDir()
	file := filepath.Join(folder, "server.json")
	os.WriteFile(file, []byte(`{}`), 0o600)
	t.Setenv("WHARF_CONFIG", file)
	board, err := mirrors.OpenMirrorBoard()
	testkit.NewCheck(t).NoError(err)
	list, err := board.List()
	testkit.NewCheck(t).True(err == nil && len(list.Mirrors) == 0)
}
