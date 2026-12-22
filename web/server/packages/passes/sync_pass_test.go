package passes_test

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/passes"
	"wharf/remote"
	"wharf/testkit"
)

type passSetup struct {
	bucket *testkit.FakeBucket
	root   string
	record string
	pass   passes.SyncPass
}

func newPass(t *testing.T) passSetup {
	bucket := testkit.NewFakeBucket(t)
	root := t.TempDir()
	record := filepath.Join(t.TempDir(), "pair", "sync-record.jsonl")
	os.MkdirAll(filepath.Dir(record), 0o755)
	store := remote.NewStore(remote.Place{Endpoint: bucket.Address, Region: "us-east-1", Bucket: "b"}, remote.AccessKey{Id: "id", Secret: "secret"})
	return passSetup{bucket: bucket, root: root, record: record, pass: passes.SyncPass{
		Root: root, Files: store.Files(context.Background()).WithPause(testkit.NoPause), Rules: passes.UsualRules().With([]string{".wharf-trash"}, []string{".wharf-upload"}),
		Record: passes.NewRecordFile(record), Now: time.Date(2026, 12, 22, 23, 0, 0, 0, time.UTC), Present: func() error { return nil },
	}}
}

func (setup passSetup) write(path string, text string) {
	full := filepath.Join(setup.root, path)
	os.MkdirAll(filepath.Dir(full), 0o755)
	os.WriteFile(full, []byte(text), 0o600)
}

func (setup passSetup) remove(path string) {
	os.RemoveAll(filepath.Join(setup.root, path))
}

func (setup passSetup) run(t *testing.T) passes.PassReport {
	report, err := setup.pass.Run(context.Background())
	testkit.NewCheck(t).NoError(err)
	return report
}

func (setup passSetup) numbered(count int) {
	for _, letter := range strings.Split("abcdefghijklmnopqrstuvwxyz", "")[:count] {
		setup.write(letter+".txt", letter)
	}
}

func TestNewFilesAreUploadedOnce(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.write("trip/b & <c>.txt", "bb")
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 2)
	testkit.NewCheck(t).Equal("a.txt trip/b & <c>.txt", setup.bucket.Keys())
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 0 && setup.bucket.Count("PUT") == 2)
}

func TestAnEditedFileIsUploadedAgain(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "old")
	setup.run(t)
	setup.write("a.txt", "newer")
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 1)
	testkit.NewCheck(t).Equal("newer", setup.bucket.Text("a.txt"))
}

func TestAChangedObjectIsPutRight(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "mine")
	setup.run(t)
	setup.bucket.Put("a.txt", "other")
	setup.run(t)
	testkit.NewCheck(t).Equal("mine", setup.bucket.Text("a.txt"))
	setup.bucket.Remove("a.txt")
	setup.run(t)
	testkit.NewCheck(t).Equal("mine", setup.bucket.Text("a.txt"))
}

func TestADeletedFileMovesToTheDeletedArea(t *testing.T) {
	setup := newPass(t)
	setup.write("trip/a.txt", "a")
	setup.run(t)
	setup.remove("trip")
	testkit.NewCheck(t).True(setup.run(t).Trashed == 1)
	testkit.NewCheck(t).Equal(".wharf-deleted/2026-12-22/trip/a.txt", setup.bucket.Keys())
	testkit.NewCheck(t).True(setup.run(t).Trashed == 0)
}

func TestTheSameContentIsNotSentAgain(t *testing.T) {
	setup := newPass(t)
	setup.write("same.txt", "same")
	setup.write("size.txt", "1234")
	setup.write("long.txt", "12345")
	setup.bucket.Put("same.txt", "same")
	setup.bucket.Put("size.txt", "4321")
	setup.bucket.Put("long.txt", "1")
	report := setup.run(t)
	testkit.NewCheck(t).True(report.Matched == 1 && report.Uploaded == 2)
	testkit.NewCheck(t).Equal("1234", setup.bucket.Text("size.txt"))
}

func TestAnUnreadableFolderKeepsItsCopies(t *testing.T) {
	setup := newPass(t)
	setup.write("trip/a.txt", "a")
	setup.run(t)
	os.Chmod(filepath.Join(setup.root, "trip"), 0)
	t.Cleanup(func() { os.Chmod(filepath.Join(setup.root, "trip"), 0o700) })
	report := setup.run(t)
	testkit.NewCheck(t).True(report.Trashed == 0 && len(report.Skipped) == 1)
	testkit.NewCheck(t).Equal("trip: it could not be read: Permission denied (os error 13)", report.Skipped[0])
	testkit.NewCheck(t).Equal("trip/a.txt", setup.bucket.Keys())
}

func TestManyDeletesNeedAnAnswer(t *testing.T) {
	setup := newPass(t)
	setup.numbered(20)
	setup.run(t)
	entries, _ := filepath.Glob(filepath.Join(setup.root, "*.txt"))
	testkit.NewCheck(t).True(len(entries) == 20)
	os.RemoveAll(setup.root)
	os.Mkdir(setup.root, 0o755)
	_, err := setup.pass.Run(context.Background())
	var many *passes.TooManyDeletes
	testkit.NewCheck(t).True(errors.As(err, &many) && many.Count == 20 && strings.HasPrefix(err.Error(), "Wharf stopped because this pass would remove 20 of 20 synced files"))
	setup.pass.AllowDeletes = true
	testkit.NewCheck(t).True(setup.run(t).Trashed == 20)
}

func TestADriveThatGoesAwayDeletesNothing(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.write("b.txt", "b")
	setup.run(t)
	setup.remove("a.txt")
	gone := errors.New("the drive is gone")
	setup.pass.Present = func() error { return gone }
	_, err := setup.pass.Run(context.Background())
	testkit.NewCheck(t).True(errors.Is(err, gone))
	answers := []error{nil, gone}
	setup.pass.Present = func() error {
		next := answers[0]
		answers = answers[1:]
		return next
	}
	report := setup.run(t)
	testkit.NewCheck(t).True(report.Trashed == 0 && len(report.Failed) == 1)
	testkit.NewCheck(t).Equal("a.txt b.txt", setup.bucket.Keys())
}

func TestAFileThatChangesMeanwhileWaits(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.bucket.Before = func(action string) {
		map[bool]func(){true: func() { setup.write("a.txt", "longer") }, false: func() {}}[action == "PUT"]()
	}
	report := setup.run(t)
	testkit.NewCheck(t).True(report.Uploaded == 0 && report.Skipped[0] == "a.txt: it changed while Wharf was syncing it; the next pass will sync it")
	setup.bucket.Before = func(string) {}
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 1 && setup.bucket.Text("a.txt") == "longer")
}

func TestAFileOrObjectThatChangesBeforeItsStepWaits(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.bucket.Before = func(action string) {
		map[string]func(){"HEAD": func() { setup.bucket.Put("a.txt", "new") }, "LIST": func() {}, "GET": func() {}}[action]()
	}
	testkit.NewCheck(t).True(len(setup.run(t).Skipped) == 1)
	other := newPass(t)
	other.write("b.txt", "b")
	other.bucket.Before = func(action string) { other.remove("b.txt") }
	testkit.NewCheck(t).True(len(other.run(t).Skipped) == 1)
}

func TestAFileThatComesBackKeepsItsCopy(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.run(t)
	setup.remove("a.txt")
	setup.bucket.Before = func(string) { setup.write("a.txt", "a") }
	report := setup.run(t)
	testkit.NewCheck(t).True(report.Trashed == 0 && len(report.Skipped) == 1 && setup.bucket.Keys() == "a.txt")
}

func TestARefusedUploadIsAProblemAndTheRestGoesOn(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.bucket.Refuse["PUT"] = 403
	report := setup.run(t)
	testkit.NewCheck(t).True(len(report.Failed) == 1 && strings.HasPrefix(report.Failed[0], "a.txt: the storage service refused to store an object"))
	setup.bucket.Refuse["HEAD"] = 403
	testkit.NewCheck(t).True(len(setup.run(t).Failed) == 1)
}

func TestUnreadableFilesAreProblems(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "aaaa")
	setup.bucket.Put("a.txt", "bbbb")
	os.Chmod(filepath.Join(setup.root, "a.txt"), 0)
	testkit.NewCheck(t).True(len(setup.run(t).Failed) == 1 && setup.bucket.Text("a.txt") == "bbbb")
	other := newPass(t)
	other.write("trip/b.txt", "b")
	other.bucket.Before = func(string) { os.Chmod(filepath.Join(other.root, "trip"), 0) }
	t.Cleanup(func() { os.Chmod(filepath.Join(other.root, "trip"), 0o700) })
	testkit.NewCheck(t).True(len(other.run(t).Failed) == 1)
}

func TestNamesThatDifferOnlyInCaseClash(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.bucket.Put("A.txt", "A")
	report := setup.run(t)
	testkit.NewCheck(t).Equal("A.txt a.txt", strings.Join(report.Clashes, " "))
	testkit.NewCheck(t).Equal("A.txt", setup.bucket.Keys())
}

func TestIgnoredAndUnsafeNamesStayOut(t *testing.T) {
	setup := newPass(t)
	setup.write(".DS_Store", "x")
	setup.write("~$doc.docx", "x")
	setup.write("film.MP4.PART", "x")
	setup.write("12AB34CD", "x")
	setup.write(".wharf-trash/a.txt", "x")
	setup.write("up.wharf-upload", "x")
	setup.write("12345678", "kept")
	setup.write("abcdef12/kept.txt", "kept")
	setup.write(`bad\name.txt`, "x")
	os.Symlink("12345678", filepath.Join(setup.root, "link"))
	setup.bucket.Put("folder/", "")
	setup.bucket.Put(".git/config", "left alone")
	report := setup.run(t)
	testkit.NewCheck(t).Equal(".git/config 12345678 abcdef12/kept.txt folder/", setup.bucket.Keys())
	testkit.NewCheck(t).True(len(report.Skipped) == 3)
}

func TestOldDeletedCopiesArePurged(t *testing.T) {
	setup := newPass(t)
	setup.bucket.Put(".wharf-deleted/2026-11-21/old.txt", "x")
	setup.bucket.Put(".wharf-deleted/2026-11-22/kept.txt", "x")
	setup.bucket.Put(".wharf-deleted/soon/kept.txt", "x")
	setup.bucket.Refuse["DELETE"] = 403
	testkit.NewCheck(t).True(len(setup.run(t).Failed) == 1)
	delete(setup.bucket.Refuse, "DELETE")
	testkit.NewCheck(t).True(setup.run(t).Purged == 1)
	testkit.NewCheck(t).Equal(".wharf-deleted/2026-11-22/kept.txt .wharf-deleted/soon/kept.txt", setup.bucket.Keys())
}

func TestAForgottenPairOfFilesLeavesTheRecord(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.run(t)
	setup.remove("a.txt")
	setup.bucket.Remove("a.txt")
	setup.run(t)
	text, _ := os.ReadFile(setup.record)
	testkit.NewCheck(t).Equal("{\"format\":\"wharf-record\",\"version\":1}\n", string(text))
}

func TestAPassStopsWhenItIsToldTo(t *testing.T) {
	setup := newPass(t)
	setup.numbered(9)
	waiting, stop := context.WithCancel(context.Background())
	setup.bucket.Before = func(action string) { map[bool]func(){true: stop, false: func() {}}[action == "PUT"]() }
	report, err := setup.pass.Run(waiting)
	testkit.NewCheck(t).True(errors.Is(err, context.Canceled) && report.Uploaded < 9)
	_, before := setup.pass.Run(waiting)
	testkit.NewCheck(t).True(errors.Is(before, context.Canceled))
}

func TestAPassNeedsItsDriveBucketAndRecord(t *testing.T) {
	setup := newPass(t)
	setup.bucket.Refuse["LIST"] = 403
	_, list := setup.pass.Run(context.Background())
	delete(setup.bucket.Refuse, "LIST")
	os.WriteFile(setup.record, []byte("{}\n"), 0o600)
	_, format := setup.pass.Run(context.Background())
	os.WriteFile(setup.record, []byte("{\"format\":\"wharf-record\",\"version\":1}\n{"), 0o600)
	_, cut := setup.pass.Run(context.Background())
	os.Chmod(setup.record, 0)
	_, locked := setup.pass.Run(context.Background())
	os.RemoveAll(setup.root)
	_, drive := setup.pass.Run(context.Background())
	testkit.NewCheck(t).True(list != nil && format != nil && cut != nil && locked != nil)
	testkit.NewCheck(t).Equal("could not open the folder "+setup.root+": No such file or directory (os error 2)", drive.Error())
}

func TestAFolderWithoutEntryRightsKeepsItsCopies(t *testing.T) {
	setup := newPass(t)
	setup.write("trip/a.txt", "a")
	setup.run(t)
	os.Chmod(filepath.Join(setup.root, "trip"), 0o400)
	t.Cleanup(func() { os.Chmod(filepath.Join(setup.root, "trip"), 0o700) })
	testkit.NewCheck(t).True(setup.run(t).Trashed == 0 && setup.bucket.Keys() == "trip/a.txt")
}

func TestARecordThatBreaksDuringTheDeletesIsAnError(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "a")
	setup.run(t)
	setup.remove("a.txt")
	setup.bucket.Before = func(action string) {
		map[bool]func(){true: func() { os.Mkdir(setup.record+".tmp", 0o700) }, false: func() {}}[action == "COPY"]()
	}
	_, err := setup.pass.Run(context.Background())
	testkit.NewCheck(t).True(err != nil)
}

func TestSkippedNamesHaveAReason(t *testing.T) {
	testkit.NewCheck(t).Equal("the name is not valid Unicode", passes.SkipReason{}.Of("\xff", 0))
	testkit.NewCheck(t).Equal("only ordinary files are synced", passes.SkipReason{}.Of("pipe", os.ModeNamedPipe))
	testkit.NewCheck(t).Equal("links are not synced", passes.SkipReason{}.Of("link", os.ModeSymlink))
	testkit.NewCheck(t).Equal("", passes.SkipReason{}.Of("folder", os.ModeDir))
}

func TestALargeFileWithANewTagIsNotSentAgain(t *testing.T) {
	setup := newPass(t)
	setup.pass.Files = setup.pass.Files.WithSizes(4, 2)
	setup.write("big.mov", "123456789")
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 1 && setup.bucket.Count("PART") == 5)
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 0)
	setup.bucket.Put("big.mov", "123456789")
	report := setup.run(t)
	testkit.NewCheck(t).True(report.Uploaded == 0 && report.Matched == 1)
	testkit.NewCheck(t).True(setup.run(t).Matched == 0 && setup.bucket.Count("PART") == 5)
}

func TestAnObjectWithOtherContentOfTheSameSizeIsPutRight(t *testing.T) {
	setup := newPass(t)
	setup.write("a.txt", "mine")
	setup.run(t)
	setup.bucket.Put("a.txt", "evil")
	testkit.NewCheck(t).True(setup.run(t).Uploaded == 1 && setup.bucket.Text("a.txt") == "mine")
}
