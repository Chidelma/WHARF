package mirrors_test

import (
	"context"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/buckets"
	"wharf/mirrors"
	"wharf/settings"
	"wharf/testkit"
)

type restoreSetup struct {
	turnSetup
	fresh string
}

func newRestore(t *testing.T) restoreSetup {
	setup := newTurn(t)
	setup.run(t)
	root := filepath.Dir(setup.drive)
	drives := []settings.SharedDrive{}
	for _, name := range []string{"Docs", "Fresh", "Spare", "Locked"} {
		os.MkdirAll(filepath.Join(root, name), 0o755)
		drives = append(drives, settings.SharedDrive{Path: filepath.Join(root, name), Access: map[bool]string{true: "read-only", false: "read-write"}[name == "Locked"]})
	}
	drives = append(drives, settings.SharedDrive{Path: root, Access: "read-write"})
	found := settings.ServerSettings{Folder: setup.folder, SharedDrives: drives, Buckets: []settings.ConnectedBucket{
		{Id: "p", Name: "Backup", Endpoint: setup.bucket.Address, Region: "us-east-1", Bucket: "photos", Profile: "lab"},
	}}
	setup.board = mirrors.NewMirrorBoard(found, []string{root}, buckets.NewBucketBoard(found, buckets.AwsFiles{Credentials: filepath.Join(setup.folder, "credentials")}, nil))
	return restoreSetup{turnSetup: setup, fresh: filepath.Join(root, "Fresh")}
}

func (setup restoreSetup) ask(t *testing.T) {
	testkit.NewCheck(t).NoError(setup.board.Restore("pair-1", keyOf(setup.fresh)))
}

func (setup restoreSetup) refusal(id string, name string) string {
	return setup.board.Restore(id, keyOf(filepath.Join(filepath.Dir(setup.drive), name))).Error()
}

func (setup restoreSetup) text(path string) string {
	data, _ := os.ReadFile(filepath.Join(setup.fresh, path))
	return string(data)
}

func (setup restoreSetup) waits() bool {
	_, waiting := mirrors.NewWishes(filepath.Join(setup.folder, "server-mirrors", "pairs", "pair-1")).Restore()
	return waiting
}

func TestABackupIsRestoredToANewDriveThatThenTakesOver(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	testkit.NewCheck(t).Equal("restoring", setup.view(t).State)
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "idle" && view.DrivePath == setup.fresh && view.LastSyncedSeconds != nil)
	testkit.NewCheck(t).Equal("a", setup.text("a.txt"))
	mark := setup.text(".wharf-drive")
	old, _ := os.ReadFile(filepath.Join(setup.drive, ".wharf-drive"))
	testkit.NewCheck(t).True(mark != "" && mark == setup.bucket.Text(".wharf-drive") && mark != string(old))
	testkit.NewCheck(t).True(setup.text(".wharf-restore") == "" && !setup.waits())
	os.WriteFile(filepath.Join(setup.fresh, "b.txt"), []byte("b"), 0o600)
	os.WriteFile(filepath.Join(setup.drive, "old.txt"), []byte("old"), 0o600)
	view = setup.run(t)
	testkit.NewCheck(t).True(view.Uploaded == 1 && view.Deleted == 0 && view.Matched == 0)
	testkit.NewCheck(t).Equal(".wharf-drive a.txt b.txt", setup.bucket.Keys())
}

func TestAPausedMirrorIsRestoredAndStaysPaused(t *testing.T) {
	setup := newRestore(t)
	testkit.NewCheck(t).NoError(setup.board.Pause("pair-1", true))
	setup.ask(t)
	testkit.NewCheck(t).Equal("restoring", setup.view(t).State)
	testkit.NewCheck(t).True(setup.run(t).Paused && setup.text("a.txt") == "a")
}

func TestARestoreNeedsAnEmptyWritableDriveOfItsOwn(t *testing.T) {
	setup := newRestore(t)
	root := filepath.Dir(setup.drive)
	testkit.NewCheck(t).True(strings.Contains(setup.refusal("pair-1", "Docs"), "is not empty"))
	testkit.NewCheck(t).True(strings.Contains(setup.refusal("pair-1", "Locked"), "for reading only"))
	testkit.NewCheck(t).Equal("this drive is not shared", setup.refusal("pair-1", "Nowhere"))
	testkit.NewCheck(t).Equal("this folder does not exist", setup.refusal("pair-9", "Fresh"))
	os.MkdirAll(filepath.Join(setup.fresh, ".Trashes"), 0o755)
	os.Chmod(setup.fresh, 0o555)
	testkit.NewCheck(t).True(strings.Contains(setup.refusal("pair-1", "Fresh"), "cannot write"))
	os.Chmod(setup.fresh, 0o000)
	testkit.NewCheck(t).True(strings.Contains(setup.refusal("pair-1", "Fresh"), "not connected"))
	os.Chmod(setup.fresh, 0o755)
	os.Remove(filepath.Join(root, "Spare"))
	testkit.NewCheck(t).True(strings.Contains(setup.refusal("pair-1", "Spare"), "not connected"))
	testkit.NewCheck(t).True(!setup.waits())
}

func TestADriveOfAnotherMirrorIsRefused(t *testing.T) {
	setup := newRestore(t)
	text, _ := os.ReadFile(setup.pairs())
	other := strings.Replace(strings.Replace(string(text), `"pair-1"`, `"pair-2"`, 1), setup.drive, setup.fresh, 1)
	start, end := strings.Index(other, "[")+1, strings.LastIndex(other, "]")
	at := strings.LastIndex(string(text), "]")
	os.WriteFile(setup.pairs(), []byte(string(text)[:at]+","+other[start:end]+string(text)[at:]), 0o600)
	testkit.NewCheck(t).True(strings.Contains(setup.refusal("pair-1", "Fresh"), "already synced"))
}

func TestAFileThatFailsKeepsTheOldDriveAndTheBackup(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("b", "file")
	setup.bucket.Put("b/c.txt", "inside")
	setup.ask(t)
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "failed" && strings.Contains(view.Detail, "1 files could not be restored"))
	testkit.NewCheck(t).True(view.DrivePath == setup.drive && setup.waits())
	testkit.NewCheck(t).Equal(".wharf-drive a.txt b b/c.txt", setup.bucket.Keys())
	setup.bucket.Remove("b")
	os.RemoveAll(filepath.Join(setup.fresh, "b"))
	testkit.NewCheck(t).True(setup.run(t).DrivePath == setup.fresh && setup.text("b/c.txt") == "inside")
}

func TestARestoreWithoutItsDriveIsDroppedAndTheOldDriveGoesOn(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	os.Remove(filepath.Join(setup.fresh, ".wharf-restore"))
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "failed" && strings.Contains(view.Detail, "not connected") && !setup.waits())
	entries, _ := os.ReadDir(setup.fresh)
	testkit.NewCheck(t).True(len(entries) == 0 && setup.run(t).State == "idle")
}

func TestABucketOfAnotherDriveIsNotRestored(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	setup.bucket.Put(".wharf-drive", "other\n")
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "failed" && strings.Contains(view.Detail, "belongs to another drive") && setup.waits())
	setup.bucket.Refuse["GET"] = 403
	testkit.NewCheck(t).Equal("failed", setup.run(t).State)
	delete(setup.bucket.Refuse, "GET")
	setup.bucket.Remove(".wharf-drive")
	testkit.NewCheck(t).Equal(setup.fresh, setup.run(t).DrivePath)
}

func TestARefusedClaimIsTriedAgain(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	setup.bucket.Refuse["PUT"] = 403
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "failed" && view.DrivePath == setup.drive && setup.waits())
	delete(setup.bucket.Refuse, "PUT")
	testkit.NewCheck(t).True(setup.run(t).DrivePath == setup.fresh && !setup.waits())
}

func TestAListThatFailsIsShown(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	setup.bucket.Refuse["LIST"] = 403
	testkit.NewCheck(t).True(strings.Contains(setup.run(t).Detail, "list the bucket"))
}

func TestAnotherDriveChosenMeanwhileWins(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	spare := filepath.Join(filepath.Dir(setup.drive), "Spare")
	setup.bucket.Before = func(action string) {
		map[bool]func(){true: func() { setup.board.Restore("pair-1", keyOf(spare)) }, false: func() {}}[action == "LIST"]()
	}
	view := setup.run(t)
	testkit.NewCheck(t).True(view.DrivePath == setup.drive && setup.waits())
	setup.bucket.Before = func(string) {}
	testkit.NewCheck(t).True(setup.run(t).DrivePath == spare && !setup.waits())
}

func TestAStoppedRestoreGoesOnLater(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	waiting, stop := context.WithCancel(context.Background())
	setup.bucket.Before = func(action string) { map[bool]func(){true: stop, false: func() {}}[action == "LIST"]() }
	turn, _ := setup.board.Turn("pair-1")
	testkit.NewCheck(t).NoError(turn.Run(waiting))
	testkit.NewCheck(t).True(setup.view(t).State == "restoring" && setup.waits())
	setup.bucket.Before = func(string) {}
	testkit.NewCheck(t).Equal(setup.fresh, setup.run(t).DrivePath)
}

func TestAMirrorRemovedDuringItsRestoreLeavesNothing(t *testing.T) {
	setup := newRestore(t)
	setup.ask(t)
	turn, _ := setup.board.Turn("pair-1")
	setup.bucket.Before = func(action string) {
		map[bool]func(){true: func() { setup.board.Remove("pair-1") }, false: func() {}}[action == "LIST"]()
	}
	testkit.NewCheck(t).NoError(turn.Run(context.Background()))
	_, err := os.Stat(filepath.Join(setup.folder, "server-mirrors", "pairs", "pair-1"))
	testkit.NewCheck(t).True(os.IsNotExist(err))
}
