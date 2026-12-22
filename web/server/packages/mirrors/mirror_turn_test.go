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

type turnSetup struct {
	board  mirrors.MirrorBoard
	bucket *testkit.FakeBucket
	drive  string
	folder string
}

func newTurn(t *testing.T) turnSetup {
	bucket := testkit.NewFakeBucket(t)
	root, _ := filepath.EvalSymlinks(t.TempDir())
	folder, _ := filepath.EvalSymlinks(t.TempDir())
	drive := filepath.Join(root, "Docs")
	os.Mkdir(drive, 0o755)
	os.WriteFile(filepath.Join(drive, "a.txt"), []byte("a"), 0o600)
	os.WriteFile(filepath.Join(folder, "credentials"), []byte("[lab]\naws_access_key_id = A\naws_secret_access_key = B\n"), 0o600)
	found := settings.ServerSettings{
		Folder: folder, SharedDrives: []settings.SharedDrive{{Path: drive, Access: "read-write"}},
		Buckets: []settings.ConnectedBucket{{Id: "p", Name: "Backup", Endpoint: bucket.Address, Region: "us-east-1", Bucket: "photos", Profile: "lab"}},
	}
	board := mirrors.NewMirrorBoard(found, []string{root}, buckets.NewBucketBoard(found, buckets.AwsFiles{Credentials: filepath.Join(folder, "credentials")}, nil))
	testkit.NewCheck(t).NoError(board.Add(keyOf(drive), "bucket-p"))
	return turnSetup{board: board, bucket: bucket, drive: drive, folder: folder}
}

func (setup turnSetup) run(t *testing.T) mirrors.MirrorView {
	turn, err := setup.board.Turn("pair-1")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).NoError(turn.Run(context.Background()))
	return setup.view(t)
}

func (setup turnSetup) view(t *testing.T) mirrors.MirrorView {
	list, err := setup.board.List()
	testkit.NewCheck(t).NoError(err)
	return list.Mirrors[0]
}

func (setup turnSetup) pairs() string {
	return filepath.Join(setup.folder, "server-mirrors", "pairs.json")
}

func TestATurnCopiesTheDriveAndTellsAboutIt(t *testing.T) {
	setup := newTurn(t)
	view := setup.run(t)
	testkit.NewCheck(t).Equal(".wharf-drive a.txt", setup.bucket.Keys())
	testkit.NewCheck(t).True(view.State == "idle" && view.Uploaded == 1 && view.LastSyncedSeconds != nil && len(view.Problems) == 0)
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 0)
}

func TestAPausedMirrorCopiesNothing(t *testing.T) {
	setup := newTurn(t)
	testkit.NewCheck(t).NoError(setup.board.Pause("pair-1", true))
	testkit.NewCheck(t).NoError(setup.board.Ask("pair-1", mirrors.Wishes{}.AllowDeletes()))
	testkit.NewCheck(t).Equal("paused", setup.run(t).State)
	testkit.NewCheck(t).Equal(".wharf-drive", setup.bucket.Keys())
	left, _ := filepath.Glob(filepath.Join(setup.folder, "server-mirrors", "pairs", "pair-1", "wanted-*"))
	testkit.NewCheck(t).True(len(left) == 0)
}

func TestADriveThatIsGoneIsNamedAndNothingIsDeleted(t *testing.T) {
	setup := newTurn(t)
	setup.run(t)
	os.Rename(setup.drive, setup.folder+"/away")
	os.Mkdir(setup.drive, 0o755)
	testkit.NewCheck(t).Equal("drive_missing", setup.run(t).State)
	testkit.NewCheck(t).Equal(".wharf-drive a.txt", setup.bucket.Keys())
}

func TestADriveThatMovedIsFollowed(t *testing.T) {
	setup := newTurn(t)
	setup.run(t)
	moved := filepath.Join(filepath.Dir(setup.drive), "Papers")
	os.Rename(setup.drive, moved)
	view := setup.run(t)
	testkit.NewCheck(t).Equal(moved, view.DrivePath)
	testkit.NewCheck(t).True(view.State == "idle" && view.Uploaded == 0 && view.Deleted == 0)
}

func TestABucketOfAnotherDriveIsLeftAlone(t *testing.T) {
	setup := newTurn(t)
	setup.bucket.Put(".wharf-drive", "other\n")
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "failed" && strings.Contains(view.Detail, "belongs to another drive"))
	setup.bucket.Refuse["GET"] = 403
	testkit.NewCheck(t).Equal("failed", setup.run(t).State)
	os.Remove(filepath.Join(setup.folder, "credentials"))
	testkit.NewCheck(t).True(strings.Contains(setup.run(t).Detail, "AWS profile"))
	testkit.NewCheck(t).Equal(".wharf-drive", setup.bucket.Keys())
}

func TestABrokenPassIsAFailure(t *testing.T) {
	setup := newTurn(t)
	setup.bucket.Refuse["LIST"] = 403
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "failed" && strings.Contains(view.Detail, "list the bucket"))
}

func TestManyDeletesWaitForAYes(t *testing.T) {
	setup := newTurn(t)
	names := strings.Split("abcdefghijklmnopqrstuvwxyz", "")
	for _, name := range names {
		os.WriteFile(filepath.Join(setup.drive, name+".doc"), []byte(name), 0o600)
	}
	setup.run(t)
	for _, name := range names {
		os.Remove(filepath.Join(setup.drive, name+".doc"))
	}
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "needs_approval" && strings.Contains(view.Detail, "26 of 27"))
	testkit.NewCheck(t).NoError(setup.board.Ask("pair-1", mirrors.Wishes{}.AllowDeletes()))
	view = setup.run(t)
	testkit.NewCheck(t).True(view.State == "idle" && view.Deleted == 26)
}

func TestADriveThatGoesDuringTheTurnDeletesNothing(t *testing.T) {
	setup := newTurn(t)
	setup.bucket.Before = func(string) { os.Remove(filepath.Join(setup.drive, ".wharf-drive")) }
	view := setup.run(t)
	testkit.NewCheck(t).True(view.State == "failed" && strings.Contains(view.Detail, "is not connected"))
}

func TestARemovedMirrorStopsAndLeavesNothing(t *testing.T) {
	setup := newTurn(t)
	turn, _ := setup.board.Turn("pair-1")
	setup.bucket.Before = func(action string) {
		map[bool]func(){true: func() { setup.board.Remove("pair-1") }, false: func() {}}[action == "LIST"]()
	}
	testkit.NewCheck(t).NoError(turn.Run(context.Background()))
	_, err := os.Stat(filepath.Join(setup.folder, "server-mirrors", "pairs", "pair-1"))
	testkit.NewCheck(t).True(os.IsNotExist(err))
	_, err = setup.board.Turn("pair-1")
	testkit.NewCheck(t).True(err != nil)
}

func TestAStoppedTurnKeepsTheLastStatus(t *testing.T) {
	setup := newTurn(t)
	setup.run(t)
	waiting, stop := context.WithCancel(context.Background())
	setup.bucket.Before = func(action string) { map[bool]func(){true: stop, false: func() {}}[action == "LIST"]() }
	turn, _ := setup.board.Turn("pair-1")
	testkit.NewCheck(t).NoError(turn.Run(waiting))
	testkit.NewCheck(t).True(setup.view(t).State == "idle" && setup.view(t).Uploaded == 1)
}

func TestOnlyOneTurnRunsAtATime(t *testing.T) {
	setup := newTurn(t)
	second, _ := setup.board.Turn("pair-1")
	inside := 0
	setup.bucket.Before = func(action string) {
		map[bool]func(){true: func() { inside = setup.bucket.Count("LIST"); second.Run(context.Background()) }, false: func() {}}[action == "PUT"]()
	}
	setup.run(t)
	testkit.NewCheck(t).True(inside > 0 && setup.bucket.Count("LIST") == inside && setup.bucket.Text("a.txt") == "a")
}

func TestBrokenSettingsStopATurn(t *testing.T) {
	setup := newTurn(t)
	turn, _ := setup.board.Turn("pair-1")
	os.WriteFile(setup.pairs(), []byte("{"), 0o600)
	testkit.NewCheck(t).True(turn.Run(context.Background()) != nil)
	_, err := setup.board.Turn("pair-1")
	testkit.NewCheck(t).True(err != nil)
	other := newTurn(t)
	next, _ := other.board.Turn("pair-1")
	other.bucket.Before = func(string) { os.WriteFile(other.pairs(), []byte("{"), 0o600) }
	testkit.NewCheck(t).True(next.Run(context.Background()) != nil)
}
