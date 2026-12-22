package uploads

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"testing"

	"wharf/changes"
	"wharf/testkit"
)

func openAt(t *testing.T) (Upload, string) {
	root := t.TempDir()
	drive, err := changes.OpenDriveRoot(root)
	testkit.NewCheck(t).NoError(err)
	target, err := drive.NewItem("", "a.txt")
	testkit.NewCheck(t).NoError(err)
	return Upload{root: drive, target: target, start: UploadStart{Name: "a.txt"}}, root
}

func TestAFileThatAppearsDuringTheCopyIsKept(t *testing.T) {
	upload, root := openAt(t)
	part := newPartFile(root)
	os.WriteFile(part.path, []byte("new"), 0o644)
	os.WriteFile(filepath.Join(root, "a.txt"), []byte("other"), 0o644)
	names, err := upload.placeWhen(false, part, "skip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(names) == 0)
	_, err = upload.wanted("ask")
	testkit.NewCheck(t).True(err != nil)
}

func TestAFullDriveIsAnError(t *testing.T) {
	upload, _ := openAt(t)
	testkit.NewCheck(t).True(upload.checkFilled("", &os.PathError{Op: "write", Path: "x", Err: errors.New("full")}) != nil)
}

func TestAPartNeedsItsBodyAndItsFolder(t *testing.T) {
	_, err := newPartFile(t.TempDir()).Fill(context.Background(), "/nowhere/body")
	testkit.NewCheck(t).True(err != nil)
	body := filepath.Join(t.TempDir(), "body")
	os.WriteFile(body, []byte("x"), 0o600)
	_, err = newPartFile("/nowhere").Fill(context.Background(), body)
	testkit.NewCheck(t).True(err != nil)
}

func TestAClashThatAppearsDuringTheCopyIsAsked(t *testing.T) {
	upload, root := openAt(t)
	body := filepath.Join(t.TempDir(), "body")
	os.WriteFile(body, []byte{}, 0o600)
	os.WriteFile(filepath.Join(root, "a.txt"), []byte("other"), 0o644)
	upload.start.Sha256 = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	upload.patience = upload.usualPatience()
	_, err := upload.saveThrough(newPartFile(root), body, "ask")
	testkit.NewCheck(t).True(err != nil)
	entries, _ := os.ReadDir(root)
	testkit.NewCheck(t).True(len(entries) == 1)
}
