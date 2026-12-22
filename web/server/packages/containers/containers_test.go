package containers_test

import (
	"archive/zip"
	"errors"
	"os"
	"path/filepath"
	"testing"

	"wharf/browse"
	"wharf/containers"
	"wharf/problem"
	"wharf/testkit"
)

func writeZip(path string) {
	file, _ := os.Create(path)
	writer := zip.NewWriter(file)
	writer.Create("day1/a.jpg")
	writer.Create("day1/.b.jpg")
	writer.Create("notes.txt")
	writer.Close()
	file.Close()
}

func drive(t *testing.T) (string, string) {
	root, outside := t.TempDir(), t.TempDir()
	os.MkdirAll(filepath.Join(root, "Photos", "box.zip", "inside"), 0o755)
	os.MkdirAll(filepath.Join(root, "Docs"), 0o755)
	os.MkdirAll(filepath.Join(root, ".wharf-trash"), 0o755)
	writeZip(filepath.Join(root, "Photos", "trip.zip"))
	writeZip(filepath.Join(root, ".wharf-trash", "old.zip"))
	writeZip(filepath.Join(outside, "far.zip"))
	os.Symlink(filepath.Join(outside, "far.zip"), filepath.Join(root, "out.zip"))
	os.Symlink(filepath.Join(root, "Photos", "trip.zip"), filepath.Join(root, "Docs", "near.zip"))
	return root, outside
}

func folders() containers.Folders {
	return containers.NewFolders(browse.NewPrivateFolders(nil))
}

func names(view browse.FolderView) string {
	text := ""
	for _, item := range view.Items {
		text += item.Name + ":" + item.Kind + ","
	}
	return text
}

func TestAZipOpensAsAReadOnlyFolder(t *testing.T) {
	root, _ := drive(t)
	view, err := folders().Read(root, "Photos/trip.zip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("day1:folder,notes.txt:file,", names(view))
	testkit.NewCheck(t).True(view.Archive && view.ReadOnly)
	testkit.NewCheck(t).Equal("Photos/trip.zip", view.Path)
}

func TestAFolderInsideAZipOpens(t *testing.T) {
	root, _ := drive(t)
	view, _ := folders().Read(root, "Photos/trip.zip/day1")
	testkit.NewCheck(t).Equal(".b.jpg:file,a.jpg:file,", names(view))
	testkit.NewCheck(t).True(view.Items[0].Hidden && !view.Items[1].Opens)
}

func TestAMissingItemInAZipDoesNotExist(t *testing.T) {
	root, _ := drive(t)
	_, err := folders().Read(root, "Photos/trip.zip/nothing")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAFileInAZipIsNotAFolder(t *testing.T) {
	root, _ := drive(t)
	_, err := folders().Read(root, "Photos/trip.zip/notes.txt")
	testkit.NewCheck(t).Equal("this is not a folder", err.Error())
}

func TestAMissingZipDoesNotExist(t *testing.T) {
	root, _ := drive(t)
	_, err := folders().Read(root, "Photos/gone.zip/day1")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAFolderNamedLikeAZipIsAFolder(t *testing.T) {
	root, _ := drive(t)
	view, err := folders().Read(root, "Photos/box.zip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("inside:folder,", names(view))
	testkit.NewCheck(t).True(!view.Archive)
}

func TestAZipInWharfsOwnFolderIsHidden(t *testing.T) {
	root, _ := drive(t)
	_, err := folders().Read(root, ".wharf-trash/old.zip")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestALinkToAZipOutsideTheDriveIsRefused(t *testing.T) {
	root, _ := drive(t)
	_, err := folders().Read(root, "out.zip")
	testkit.NewCheck(t).Equal("this folder leads outside its drive", err.Error())
}

func TestALinkToAZipOutsideTheShareIsRefused(t *testing.T) {
	root, _ := drive(t)
	_, err := folders().ReadBelow(root, "Docs", "near.zip")
	testkit.NewCheck(t).Equal("this folder leads outside its drive", err.Error())
}

func TestASharedZipOpens(t *testing.T) {
	root, _ := drive(t)
	view, err := folders().ReadBelow(root, "Photos/trip.zip", "day1")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal(".b.jpg:file,a.jpg:file,", names(view))
}

func TestAShareInsideAZipCannotBeRead(t *testing.T) {
	root, _ := drive(t)
	_, err := folders().ReadBelow(root, "Photos/trip.zip/day1", "")
	testkit.NewCheck(t).True(err != nil)
}

func TestAPlainSharedFolderIsRead(t *testing.T) {
	root, _ := drive(t)
	view, err := folders().ReadBelow(root, "Photos", "box.zip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("box.zip", view.Path)
}

func TestABrokenZipCannotBeOpened(t *testing.T) {
	root, _ := drive(t)
	os.WriteFile(filepath.Join(root, "bad.zip"), []byte("nope"), 0o644)
	_, err := folders().Read(root, "bad.zip")
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}
