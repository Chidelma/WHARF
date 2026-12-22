package people_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/drives"
	"wharf/people"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
	"wharf/volumes"
)

type mounted struct {
	paths []string
}

func (mounts mounted) NetworkMounts() []string {
	return mounts.paths
}

type unmeasured struct{}

func (unmeasured) SpaceOf(string) *volumes.Space {
	return nil
}

type rig struct {
	drive  string
	other  string
	folder string
}

func newRig(t *testing.T, text string) rig {
	set := rig{drive: t.TempDir(), other: t.TempDir(), folder: t.TempDir()}
	text = strings.NewReplacer("DRIVE", set.drive, "OTHER", set.other).Replace(text)
	testkit.NewCheck(t).NoError(os.WriteFile(set.file("server.json"), []byte(text), 0o600))
	return set
}

func openDrives(t *testing.T) rig {
	set := newRig(t, `{"listen":"127.0.0.1:1","shared_drives":[{"path":"DRIVE","access":"read-write"}],"people":{"drives":["DRIVE","/gone/Old"]}}`)
	testkit.NewCheck(t).NoError(os.WriteFile(set.file("accounts.json"), []byte(`{"accounts":[{"name":"Ada","admin":false},{"name":"bea","admin":true}]}`), 0o600))
	return set
}

func (set rig) file(name string) string {
	return filepath.Join(set.folder, name)
}

func (set rig) text(name string) string {
	data, _ := os.ReadFile(set.file(name))
	return string(data)
}

func (set rig) board(t *testing.T) people.Board {
	found, err := settings.Load(set.file("server.json"))
	testkit.NewCheck(t).NoError(err)
	list := volumes.NewVolumeList(mounted{paths: []string{set.drive, set.other}}, unmeasured{}, time.Second)
	return people.NewBoard(found, list)
}

func key(path string) string {
	return drives.DriveKey{}.Of(path)
}

func ada() string {
	return people.VaultKey{}.Of("ada")
}

func messageOf(report people.Report, err error) string {
	if err == nil {
		return ""
	}
	return err.Error()
}

func TestAVaultKeyIgnoresLetterCase(t *testing.T) {
	testkit.NewCheck(t).Equal(people.VaultKey{}.Of("ada"), people.VaultKey{}.Of(" ADA "))
	testkit.NewCheck(t).True(strings.HasPrefix(ada(), "vault-"))
}

func TestTheReportListsDrivesLimitsAndPeople(t *testing.T) {
	set := openDrives(t)
	report, err := set.board(t).Report()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(report.Drives) == 3 && len(report.People) == 2)
	testkit.NewCheck(t).True(report.Drives[0].Open && report.Drives[0].Connected && report.Drives[0].Writable)
	testkit.NewCheck(t).True(!report.Drives[1].Open && report.Drives[1].Connected && !report.Drives[1].Writable)
	testkit.NewCheck(t).True(report.Drives[2].Open && !report.Drives[2].Connected)
	testkit.NewCheck(t).Equal("Old", report.Drives[2].Name)
	testkit.NewCheck(t).Equal("Ada", report.People[0].Name)
	testkit.NewCheck(t).True(report.Limits.FileBytes == nil && report.People[1].Admin)
}

func TestADriveOpensForPeople(t *testing.T) {
	set := newRig(t, `{"listen":"127.0.0.1:1"}`)
	report, err := set.board(t).SetDrive(key(set.drive), true)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(report.Drives[0].Open && report.Drives[0].Writable && !report.Drives[1].Open)
	info, err := os.Stat(filepath.Join(set.drive, "Vaults"))
	testkit.NewCheck(t).True(err == nil && info.IsDir())
	testkit.NewCheck(t).True(strings.Contains(set.text("server.json"), `"listen"`))
}

func TestADriveClosesForPeople(t *testing.T) {
	set := openDrives(t)
	report, err := set.board(t).SetDrive(key(set.drive), false)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(!report.Drives[0].Open && report.Drives[0].Writable && len(report.Drives) == 3)
}

func TestOpeningADriveIsRefusedWhenItIsWrong(t *testing.T) {
	set := newRig(t, `{}`)
	testkit.NewCheck(t).Equal("the server is not connected to this network drive now", messageOf(set.board(t).SetDrive("0", true)))
	os.WriteFile(set.file("apps.json"), []byte(`{"apps":[{"name":"photos","drive":"`+set.drive+`"}]}`), 0o600)
	var clash *problem.Conflict
	_, err := set.board(t).SetDrive(key(set.drive), true)
	testkit.NewCheck(t).True(errors.As(err, &clash) && strings.Contains(err.Error(), "photos"))
	os.WriteFile(set.file("apps.json"), []byte(`{`), 0o600)
	testkit.NewCheck(t).True(messageOf(set.board(t).SetDrive(key(set.drive), true)) != "")
}

func TestAVaultsFolderThatCannotBeMadeIsReported(t *testing.T) {
	set := newRig(t, `{}`)
	os.WriteFile(filepath.Join(set.drive, "Vaults"), nil, 0o600)
	testkit.NewCheck(t).True(strings.Contains(messageOf(set.board(t).SetDrive(key(set.drive), true)), "the Vaults folder cannot be made"))
}

func TestTheLimitIsSetAndCleared(t *testing.T) {
	set := openDrives(t)
	size := int64(5)
	report, err := set.board(t).SetLimits(&size)
	testkit.NewCheck(t).True(err == nil && *report.Limits.FileBytes == 5)
	report, err = set.board(t).SetLimits(nil)
	testkit.NewCheck(t).True(err == nil && report.Limits.FileBytes == nil)
	negative := int64(-1)
	testkit.NewCheck(t).Equal("a size is a number of bytes, 0 or more", messageOf(set.board(t).SetLimits(&negative)))
}

func TestAChangeThatCannotBeSavedIsReported(t *testing.T) {
	set := openDrives(t)
	board := set.board(t)
	os.Remove(set.file("server.json"))
	testkit.NewCheck(t).True(strings.Contains(messageOf(board.SetLimits(nil)), "the settings file cannot be saved"))
	testkit.NewCheck(t).True(strings.Contains(messageOf(board.SetAdmin(ada(), true)), "the settings file cannot be saved"))
}

func TestAPersonBecomesAnAdminAndBack(t *testing.T) {
	set := openDrives(t)
	report, err := set.board(t).SetAdmin(ada(), true)
	testkit.NewCheck(t).True(err == nil && report.People[0].Admin && report.People[1].Admin)
	report, err = set.board(t).SetAdmin(ada(), false)
	testkit.NewCheck(t).True(err == nil && !report.People[0].Admin)
	var missing *problem.NotFound
	_, err = set.board(t).SetAdmin("vault-0", true)
	testkit.NewCheck(t).True(errors.As(err, &missing))
}

func TestRemovingAPersonForgetsTheirShares(t *testing.T) {
	set := openDrives(t)
	os.WriteFile(set.file("shares.json"), []byte(`{"shares":[{"id":"1","label":"a","place":{"owner":"ada","drive":"d","path":"a"},"everyone":"view"},{"id":"2","label":"b","place":{"owner":"bea","drive":"d","path":"b"},"people":{"ada":"view"}},{"id":"3","label":"c","place":{"owner":"bea","drive":"d","path":"c"},"people":{"ada":"edit","carl":"view"}}]}`), 0o600)
	report, err := set.board(t).Remove(ada())
	testkit.NewCheck(t).True(err == nil && len(report.People) == 1)
	shares := set.text("shares.json")
	testkit.NewCheck(t).True(!strings.Contains(shares, "ada") && strings.Contains(shares, "carl") && !strings.Contains(shares, `"b"`))
	testkit.NewCheck(t).Equal("there is no account with this name", messageOf(set.board(t).Remove(ada())))
}

func TestRemovingIsReportedWhenSharesCannotBeSaved(t *testing.T) {
	set := openDrives(t)
	os.WriteFile(set.file("shares.json"), []byte(`{`), 0o600)
	testkit.NewCheck(t).True(messageOf(set.board(t).Remove(ada())) != "")
}

func TestUnreadableBooksAreReported(t *testing.T) {
	set := openDrives(t)
	os.WriteFile(set.file("accounts.json"), []byte(`{`), 0o600)
	testkit.NewCheck(t).True(strings.Contains(messageOf(set.board(t).Report()), "the accounts cannot be read"))
	testkit.NewCheck(t).True(messageOf(set.board(t).SetAdmin(ada(), true)) != "")
	testkit.NewCheck(t).True(messageOf(set.board(t).Remove(ada())) != "")
	broken := openDrives(t)
	os.WriteFile(broken.file("apps.json"), []byte(`{`), 0o600)
	testkit.NewCheck(t).True(messageOf(broken.board(t).Report()) != "")
}

func TestTheBoardNeedsSettings(t *testing.T) {
	t.Setenv("WHARF_CONFIG", "")
	_, err := people.OpenBoard()
	testkit.NewCheck(t).True(err != nil)
}

func TestSettingsThatCannotBeReadAgainAreReported(t *testing.T) {
	set := newRig(t, `{"people_from":{"header":"cookie","proxies":[]}}`)
	board := people.NewBoard(settings.ServerSettings{File: set.file("server.json"), Folder: set.folder}, volumes.NewVolumeList(mounted{}, unmeasured{}, time.Second))
	testkit.NewCheck(t).True(strings.Contains(messageOf(board.SetLimits(nil)), "the settings file cannot be saved"))
}
