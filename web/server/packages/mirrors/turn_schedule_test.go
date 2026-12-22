package mirrors_test

import (
	"context"
	"os"
	"path/filepath"
	"testing"
	"time"

	"wharf/changes"
	"wharf/mirrors"
	"wharf/testkit"
)

func (setup turnSetup) next(t *testing.T, later time.Duration) string {
	id, err := mirrors.NewTurnSchedule(setup.folder, time.Now().Add(later)).Next()
	testkit.NewCheck(t).NoError(err)
	return id
}

func (setup turnSetup) pairFolder() string {
	return filepath.Join(setup.folder, "server-mirrors", "pairs", "pair-1")
}

func (setup turnSetup) become(t *testing.T, state string) {
	status := mirrors.NewStatusFile(setup.pairFolder())
	testkit.NewCheck(t).NoError(status.Write(status.Read().In(state, "")))
}

func TestANewMirrorIsDueAtOnceAndThenAfterItsMinutes(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	check.Equal("pair-1", setup.next(t, 0))
	setup.run(t)
	check.Equal("", setup.next(t, 4*time.Minute))
	check.Equal("pair-1", setup.next(t, 6*time.Minute))
}

func TestAWishStartsATurnAtOnce(t *testing.T) {
	for _, wish := range []string{mirrors.Wishes{}.Sync(), mirrors.Wishes{}.UseDrive(), mirrors.Wishes{}.AllowDeletes()} {
		setup := newTurn(t)
		setup.run(t)
		testkit.NewCheck(t).NoError(setup.board.Ask("pair-1", wish))
		testkit.NewCheck(t).Equal("pair-1", setup.next(t, 0))
	}
}

func TestAPausedMirrorWaitsForAWish(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	setup.run(t)
	check.NoError(setup.board.Pause("pair-1", true))
	setup.run(t)
	check.Equal("", setup.next(t, time.Hour))
	check.NoError(setup.board.Ask("pair-1", mirrors.Wishes{}.Sync()))
	check.Equal("pair-1", setup.next(t, 0))
}

func TestAMirrorWhoseDriveCameBackIsDue(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	setup.run(t)
	check.NoError(os.Rename(setup.drive, setup.folder+"/away"))
	setup.run(t)
	check.Equal("", setup.next(t, 0))
	check.NoError(os.Rename(setup.folder+"/away", setup.drive))
	check.Equal("pair-1", setup.next(t, 0))
}

func TestATurnThatWasCutOffIsDueAgain(t *testing.T) {
	setup := newTurn(t)
	setup.become(t, mirrors.MirrorStatus{}.Syncing())
	testkit.NewCheck(t).Equal("pair-1", setup.next(t, 0))
}

func TestAMirrorWithARunningTurnIsLeftAlone(t *testing.T) {
	setup := newTurn(t)
	setup.become(t, mirrors.MirrorStatus{}.Syncing())
	testkit.NewCheck(t).NoError(changes.LocalLock{}.For(setup.pairFolder()).Hold(func() error {
		testkit.NewCheck(t).Equal("", setup.next(t, time.Hour))
		return nil
	}))
}

func TestARestoreStartsAtOnceAndAFailedOneWaits(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	setup.run(t)
	check.NoError(mirrors.NewWishes(setup.pairFolder()).AskRestore(mirrors.RestoreWish{Drive: "/new", DriveId: "one"}))
	check.Equal("pair-1", setup.next(t, 0))
	setup.become(t, mirrors.MirrorStatus{}.Failed())
	check.NoError(os.Chtimes(filepath.Join(setup.pairFolder(), "wanted-restore.json"), time.Time{}, time.Now().Add(-time.Hour)))
	check.Equal("", setup.next(t, time.Minute))
	check.Equal("pair-1", setup.next(t, 6*time.Minute))
	check.NoError(os.Chtimes(filepath.Join(setup.pairFolder(), "wanted-restore.json"), time.Time{}, time.Now().Add(time.Hour)))
	check.Equal("pair-1", setup.next(t, 0))
}

func TestTheMirrorThatWaitedLongestGoesFirst(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	check.NoError(os.WriteFile(setup.pairs(), []byte(`{"version":1,"pairs":[{"id":"pair-1","check_minutes":1},{"id":"pair-2","check_minutes":0}]}`), 0o600))
	older := filepath.Join(setup.folder, "server-mirrors", "pairs", "pair-2", "status.json")
	setup.become(t, mirrors.MirrorStatus{}.Idle())
	check.NoError(os.MkdirAll(filepath.Dir(older), 0o700))
	check.NoError(os.WriteFile(older, []byte(`{"state":"idle"}`), 0o600))
	check.NoError(os.Chtimes(older, time.Time{}, time.Now().Add(-time.Hour)))
	check.Equal("pair-2", setup.next(t, 10*time.Minute))
}

func TestABrokenPairListAndALockThatCannotBeMadeAreErrors(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	t.Setenv("TMPDIR", setup.pairs())
	_, err := mirrors.NewTurnSchedule(setup.folder, time.Now()).Next()
	check.True(err != nil)
	check.NoError(os.WriteFile(setup.pairs(), []byte("{broken"), 0o600))
	_, err = mirrors.NewTurnSchedule(setup.folder, time.Now()).Next()
	check.True(err != nil)
}

func TestTheScheduleIsOpenedFromTheSettings(t *testing.T) {
	check := testkit.NewCheck(t)
	t.Setenv("WHARF_CONFIG", "")
	_, err := mirrors.OpenTurnSchedule()
	check.True(err != nil)
	folder := t.TempDir()
	check.NoError(os.WriteFile(filepath.Join(folder, "server.json"), []byte("{}"), 0o600))
	t.Setenv("WHARF_CONFIG", filepath.Join(folder, "server.json"))
	schedule, err := mirrors.OpenTurnSchedule()
	check.NoError(err)
	id, err := schedule.Next()
	check.NoError(err)
	check.Equal("", id)
}

func TestABoardRunsOneTurnByItsId(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	check.NoError(setup.board.Run(context.Background(), "pair-1"))
	check.Equal(".wharf-drive a.txt", setup.bucket.Keys())
	check.True(setup.board.Run(context.Background(), "pair-9") != nil)
}

func TestAChangeStartsATurnAfterAQuietMoment(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	setup.run(t)
	book := mirrors.NewPairBook(setup.folder)
	book.NoteChange(filepath.Join(filepath.Dir(setup.drive), "Elsewhere"))
	check.Equal("", setup.next(t, 11*time.Second))
	book.NoteChange(filepath.Join(setup.drive, "Vaults", "ada"))
	check.Equal("", setup.next(t, 0))
	check.Equal("pair-1", setup.next(t, 11*time.Second))
	check.NoError(setup.board.Pause("pair-1", true))
	setup.run(t)
	book.NoteChange(setup.drive)
	check.Equal("", setup.next(t, time.Hour))
}

func TestAChangeThatCannotBeNotedIsOnlyLogged(t *testing.T) {
	setup := newTurn(t)
	check := testkit.NewCheck(t)
	check.NoError(os.MkdirAll(filepath.Dir(setup.pairFolder()), 0o700))
	check.NoError(os.RemoveAll(setup.pairFolder()))
	check.NoError(os.WriteFile(setup.pairFolder(), nil, 0o600))
	mirrors.NewPairBook(setup.folder).NoteChange(setup.drive)
	check.NoError(os.WriteFile(setup.pairs(), []byte("{broken"), 0o600))
	mirrors.NewPairBook(setup.folder).NoteChange(setup.drive)
}
