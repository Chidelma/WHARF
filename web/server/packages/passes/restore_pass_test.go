package passes_test

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/passes"
	"wharf/testkit"
)

type restoreSetup struct {
	passSetup
	restore passes.RestorePass
	steps   []uint64
}

func newRestore(t *testing.T) *restoreSetup {
	setup := &restoreSetup{passSetup: newPass(t)}
	setup.restore = passes.RestorePass{
		Root: setup.root, Files: setup.pass.Files, Rules: setup.pass.Rules, Record: setup.pass.Record, Present: setup.pass.Present,
		Progress: func(done uint64, total uint64) { setup.steps = append(setup.steps, done, total) },
	}
	return setup
}

func (setup *restoreSetup) again(t *testing.T) passes.PassReport {
	report, err := setup.restore.Run(context.Background())
	testkit.NewCheck(t).NoError(err)
	return report
}

func (setup *restoreSetup) text(path string) string {
	data, _ := os.ReadFile(filepath.Join(setup.root, path))
	return string(data)
}

func TestARestoreBringsTheFilesBackAndTheNextPassChangesNothing(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("a.txt", "one")
	setup.bucket.Put("trip/ü & b.txt", "two")
	setup.bucket.Put("empty", "")
	setup.bucket.Put(".wharf-deleted/2026-12-01/old.txt", "old")
	setup.bucket.Put(".DS_Store", "x")
	setup.bucket.Put("../outside", "x")
	report := setup.again(t)
	testkit.NewCheck(t).True(report.Restored == 3 && len(report.Failed) == 0 && len(report.Skipped) == 1)
	testkit.NewCheck(t).Equal("one two", setup.text("a.txt")+" "+setup.text("trip/ü & b.txt"))
	entries, _ := os.ReadDir(setup.root)
	testkit.NewCheck(t).True(len(entries) == 3 && len(setup.steps) == 8 && setup.steps[6] == 3 && setup.steps[7] == 3)
	next := setup.run(t)
	testkit.NewCheck(t).True(next.Uploaded == 0 && next.Trashed == 0 && next.Matched == 0)
}

func TestARestoreGoesOnWhereItStopped(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("a.txt", "one")
	setup.bucket.Put("b.txt", "two")
	setup.write("a.txt", "one")
	setup.write("b.txt", "t")
	testkit.NewCheck(t).True(setup.again(t).Restored == 2 && setup.bucket.Count("GET") == 1)
	testkit.NewCheck(t).Equal("two", setup.text("b.txt"))
}

func TestNamesThatDifferOnlyInCaseAreNotRestored(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("a.txt", "one")
	setup.bucket.Put("A.txt", "two")
	report := setup.again(t)
	testkit.NewCheck(t).True(report.Restored == 0 && len(report.Clashes) == 2)
}

func TestAFileThatCannotBeRestoredIsNamed(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("a", "one")
	setup.bucket.Put("b/c.txt", "two")
	setup.bucket.Put("d.txt", "three")
	setup.bucket.Put("long/"+strings.Repeat("x", 250), "four")
	setup.write("b", "a file")
	os.MkdirAll(filepath.Join(setup.root, "d.txt", "full"), 0o755)
	report := setup.again(t)
	testkit.NewCheck(t).True(report.Restored == 1 && len(report.Failed) == 3)
}

func TestARefusedDownloadLeavesNothingBehind(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("a.txt", "one")
	setup.bucket.Refuse["GET"] = 403
	report := setup.again(t)
	entries, _ := os.ReadDir(setup.root)
	testkit.NewCheck(t).True(len(report.Failed) == 1 && len(entries) == 0)
}

func TestAFolderInTheWayOfAPartFileIsAFailure(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("a.txt", "one")
	asked := 0
	setup.restore.Present = func() error {
		asked++
		map[bool]func(){true: func() { setup.write("a.txt.wharf-part/x", "in the way") }, false: func() {}}[asked == 2]()
		return nil
	}
	testkit.NewCheck(t).True(len(setup.again(t).Failed) == 1)
}

func TestARestoreStopsWithoutItsDriveOrBucket(t *testing.T) {
	setup := newRestore(t)
	setup.bucket.Put("a.txt", "one")
	setup.restore.Present = func() error { return errors.New("gone") }
	_, err := setup.restore.Run(context.Background())
	testkit.NewCheck(t).Equal("gone", err.Error())
	setup.restore.Present = setup.pass.Present
	setup.bucket.Refuse["LIST"] = 403
	_, err = setup.restore.Run(context.Background())
	testkit.NewCheck(t).True(err != nil)
	delete(setup.bucket.Refuse, "LIST")
	os.RemoveAll(filepath.Dir(setup.record))
	_, err = setup.restore.Run(context.Background())
	testkit.NewCheck(t).True(strings.Contains(err.Error(), "sync record"))
}
