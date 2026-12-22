package uploads_test

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/problem"
	"wharf/testkit"
	"wharf/uploads"
)

func startFor(name string, text string) uploads.UploadStart {
	sum := sha256.Sum256([]byte(text))
	return uploads.UploadStart{Path: "Photos", Name: name, Size: uint64(len(text)), Sha256: hex.EncodeToString(sum[:])}
}

func driveWith(t *testing.T) string {
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Photos", "Trip"), 0o755)
	os.WriteFile(filepath.Join(root, "Photos", "a.txt"), []byte("old"), 0o644)
	return root
}

func staged(t *testing.T, text string) string {
	file := filepath.Join(t.TempDir(), "body")
	os.WriteFile(file, []byte(text), 0o600)
	return file
}

func save(t *testing.T, root string, start uploads.UploadStart, text string, rule uploads.ClashRule) (string, error) {
	upload, err := uploads.OpenUpload(root, start)
	testkit.NewCheck(t).NoError(err)
	names, err := upload.Save(staged(t, text), rule)
	return strings.Join(names, ","), err
}

func textOf(path string) string {
	data, _ := os.ReadFile(path)
	return string(data)
}

func partsIn(root string) string {
	found, _ := filepath.Glob(filepath.Join(root, "Photos", ".*.wharf-upload"))
	return strings.Join(found, ",")
}

func TestAWholeFileLandsInPlace(t *testing.T) {
	root := driveWith(t)
	name, err := save(t, root, startFor("new.txt", "helloworld"), "helloworld", "ask")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("new.txt", name)
	testkit.NewCheck(t).Equal("helloworld", textOf(filepath.Join(root, "Photos", "new.txt")))
	testkit.NewCheck(t).Equal("", partsIn(root))
}

func TestAnEmptyFileLandsInPlace(t *testing.T) {
	root := driveWith(t)
	name, err := save(t, root, startFor("empty", ""), "", "ask")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("empty", name)
}

func TestBytesThatDoNotFitTheStartAreRefused(t *testing.T) {
	root := driveWith(t)
	cases := map[string]string{
		"hello":       "the upload is not complete",
		"helloworld!": "the upload is longer than the file",
		"HELLOWORLD":  "the uploaded bytes do not match the file",
	}
	for sent, want := range cases {
		_, err := save(t, root, startFor("new.txt", "helloworld"), sent, "ask")
		testkit.NewCheck(t).Equal(want, err.Error())
	}
	testkit.NewCheck(t).Equal("", textOf(filepath.Join(root, "Photos", "new.txt")))
	testkit.NewCheck(t).Equal("", partsIn(root))
}

func TestAskingTellsOfTheClash(t *testing.T) {
	root := driveWith(t)
	_, err := save(t, root, startFor("a.txt", "new"), "new", "ask")
	var clash *problem.Conflict
	testkit.NewCheck(t).True(errors.As(err, &clash))
	testkit.NewCheck(t).Equal("a.txt", strings.Join(clash.Clashes, ","))
	testkit.NewCheck(t).Equal("old", textOf(filepath.Join(root, "Photos", "a.txt")))
}

func TestSkippingKeepsTheOldFile(t *testing.T) {
	root := driveWith(t)
	name, err := save(t, root, startFor("a.txt", "new"), "new", "skip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("", name)
	testkit.NewCheck(t).Equal("old", textOf(filepath.Join(root, "Photos", "a.txt")))
}

func TestKeepingBothPicksAFreeName(t *testing.T) {
	root := driveWith(t)
	name, err := save(t, root, startFor("a.txt", "new"), "new", "keep_both")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("a 2.txt", name)
	testkit.NewCheck(t).Equal("old", textOf(filepath.Join(root, "Photos", "a.txt")))
	testkit.NewCheck(t).Equal("new", textOf(filepath.Join(root, "Photos", "a 2.txt")))
}

func TestReplacingPutsTheOldFileInTheTrash(t *testing.T) {
	root := driveWith(t)
	name, err := save(t, root, startFor("a.txt", "new"), "new", "replace")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("a.txt", name)
	testkit.NewCheck(t).Equal("new", textOf(filepath.Join(root, "Photos", "a.txt")))
	list := textOf(filepath.Join(root, ".wharf-trash", "items.jsonl"))
	testkit.NewCheck(t).True(strings.Contains(list, "Photos/a.txt"))
}

func TestAWrongFileDoesNotReplaceTheOldOne(t *testing.T) {
	root := driveWith(t)
	_, err := save(t, root, startFor("a.txt", "new"), "NEW", "replace")
	testkit.NewCheck(t).Equal("the uploaded bytes do not match the file", err.Error())
	testkit.NewCheck(t).Equal("old", textOf(filepath.Join(root, "Photos", "a.txt")))
}

func TestATrashThatCannotBeMadeStopsTheReplacement(t *testing.T) {
	root := driveWith(t)
	os.WriteFile(filepath.Join(root, ".wharf-trash"), []byte("x"), 0o644)
	_, err := save(t, root, startFor("a.txt", "new"), "new", "replace")
	testkit.NewCheck(t).True(err != nil)
	testkit.NewCheck(t).Equal("old", textOf(filepath.Join(root, "Photos", "a.txt")))
	testkit.NewCheck(t).Equal("", partsIn(root))
}

func TestAnUploadNeedsAGoodHashAndFolder(t *testing.T) {
	root := driveWith(t)
	good := startFor("n.txt", "x")
	short, upper, gone := good, good, good
	short.Sha256 = "ab"
	upper.Sha256 = strings.ToUpper(good.Sha256)
	gone.Path = "Nope"
	cases := map[string]error{}
	_, cases["short"] = uploads.OpenUpload(root, short)
	_, cases["upper"] = uploads.OpenUpload(root, upper)
	_, cases["gone"] = uploads.OpenUpload(root, gone)
	_, cases["root"] = uploads.OpenUpload(filepath.Join(root, "away"), good)
	want := map[string]string{
		"short": "the uploaded bytes do not match the file",
		"upper": "the uploaded bytes do not match the file",
		"gone":  "this folder does not exist",
		"root":  "this folder does not exist",
	}
	for name, err := range cases {
		testkit.NewCheck(t).Equal(want[name], err.Error())
	}
}

func TestAMissingBodyIsAnError(t *testing.T) {
	upload, err := uploads.OpenUpload(driveWith(t), startFor("n.txt", "x"))
	testkit.NewCheck(t).NoError(err)
	_, err = upload.Save("/nowhere/body", "ask")
	testkit.NewCheck(t).True(err != nil)
}

func TestACopyThatTakesTooLongIsStopped(t *testing.T) {
	root := driveWith(t)
	upload, err := uploads.OpenUpload(root, startFor("n.txt", "x"))
	testkit.NewCheck(t).NoError(err)
	_, err = upload.WithPatience(-time.Second).Save(staged(t, "x"), "ask")
	testkit.NewCheck(t).True(strings.Contains(err.Error(), "needs too long"))
	testkit.NewCheck(t).Equal("", partsIn(root))
}

func TestOnlyKnownClashRulesAreTaken(t *testing.T) {
	empty, err := uploads.ClashRule("").Known()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("ask", string(empty))
	kept, err := uploads.ClashRule("keep_both").Known()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("keep_both", string(kept))
	_, err = uploads.ClashRule("burn").Known()
	testkit.NewCheck(t).Equal("this answer to a name clash is not allowed", err.Error())
}

func TestSizesReadLikeText(t *testing.T) {
	cases := map[uint64]string{0: "0 bytes", 999: "999 bytes", 1000: "1 KB", 1500: "1.5 KB", 5_000_000_000: "5 GB", 7_000_000_000_000_000: "7000 TB"}
	for bytes, want := range cases {
		testkit.NewCheck(t).Equal(want, uploads.SizeText{}.Of(bytes))
	}
}
