package containers_test

import (
	"os"
	"path/filepath"
	"testing"

	"wharf/containers"
	"wharf/preview"
	"wharf/testkit"
)

func fileDrive(t *testing.T) string {
	root, _ := drive(t)
	os.WriteFile(filepath.Join(root, "Docs", "note.txt"), []byte("hi"), 0o644)
	os.WriteFile(filepath.Join(root, "Photos", "far.txt"), []byte("far"), 0o644)
	os.Symlink(filepath.Join(root, "Photos", "far.txt"), filepath.Join(root, "Docs", "link.txt"))
	return root
}

func outsideText() string {
	return "this folder leads outside its drive"
}

func spot(root string, base string, rest string) containers.Spot {
	return containers.Spot{Root: root, Base: base, Rest: rest}
}

func TestAPlainFileIsReadAsText(t *testing.T) {
	view, err := containers.Files{}.Text(spot(fileDrive(t), "", "Docs/note.txt"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("hi", view.Text)
}

func TestAFileInsideAZipIsReadAsText(t *testing.T) {
	view, err := containers.Files{}.Text(spot(fileDrive(t), "", "Photos/trip.zip/notes.txt"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(view.SizeBytes == 0)
}

func TestAPlainFileIsSent(t *testing.T) {
	response, err := containers.Files{}.Answer(spot(fileDrive(t), "", "Docs/note.txt"), preview.WantedFile{})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(response.StatusCode == 200)
}

func TestAFileInsideAZipCannotBeSentYet(t *testing.T) {
	_, err := containers.Files{}.Answer(spot(fileDrive(t), "", "Photos/trip.zip/notes.txt"), preview.WantedFile{})
	testkit.NewCheck(t).Equal("this file cannot be opened: files inside an archive cannot be downloaded from the Go back end yet", err.Error())
}

func TestAFolderIsNotAFile(t *testing.T) {
	_, err := containers.Files{}.Answer(spot(fileDrive(t), "", "Docs"), preview.WantedFile{})
	testkit.NewCheck(t).Equal("this is not a file", err.Error())
}

func TestAMissingFileIsNotFound(t *testing.T) {
	_, err := containers.Files{}.Text(spot(fileDrive(t), "", "Docs/none.txt"))
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAFileInWharfsOwnFolderIsHidden(t *testing.T) {
	_, err := containers.Files{}.Text(spot(fileDrive(t), "", ".wharf-trash/a.txt"))
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAZipInWharfsOwnFolderIsNotRead(t *testing.T) {
	_, err := containers.Files{}.Text(spot(fileDrive(t), "", ".wharf-trash/old.zip/notes.txt"))
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestALinkOutOfTheShareIsRefused(t *testing.T) {
	_, err := containers.Files{}.Answer(spot(fileDrive(t), "Docs", "link.txt"), preview.WantedFile{})
	testkit.NewCheck(t).Equal(outsideText(), err.Error())
}

func TestAZipLinkOutOfTheShareIsRefused(t *testing.T) {
	_, err := containers.Files{}.Text(spot(fileDrive(t), "Docs", "near.zip/notes.txt"))
	testkit.NewCheck(t).Equal(outsideText(), err.Error())
}

func TestAShareThatIsGoneIsNotFound(t *testing.T) {
	err := containers.ShareLimit{}.Check(fileDrive(t), "Lost", "/x.txt")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAFileInASharedZipIsRead(t *testing.T) {
	view, err := containers.Files{}.Text(spot(fileDrive(t), "Photos", "trip.zip/notes.txt"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("", view.Text)
}
