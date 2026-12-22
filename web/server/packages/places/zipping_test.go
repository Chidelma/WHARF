package places_test

import (
	"archive/zip"
	"bytes"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"testing"

	"wharf/testkit"
)

func zipped(t *testing.T, answer *http.Response, err error) string {
	testkit.NewCheck(t).NoError(err)
	data, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).NoError(err)
	reader, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	testkit.NewCheck(t).NoError(err)
	text := ""
	for _, file := range reader.File {
		text += file.Name + ","
	}
	return text
}

func refusedMany(t *testing.T, id string, folder string, names string) string {
	found, key, _ := filesSetUp(t)
	_, err := found.Zipping().Many(admin(), key+id, folder, names)
	return err.Error()
}

func TestTheAdminsZipOfADriveLeavesOutTheVaults(t *testing.T) {
	found, key, _ := filesSetUp(t)
	answer, err := found.Zipping().Folder(admin(), key, "")
	testkit.NewCheck(t).Equal("Photos.txt,", zipped(t, answer, err))
}

func TestTheAdminCannotZipTheVaults(t *testing.T) {
	found, key, _ := filesSetUp(t)
	_, err := found.Zipping().Folder(admin(), key, "Vaults")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
	testkit.NewCheck(t).Equal("this folder does not exist", refusedMany(t, "", "", "Photos.txt/Vaults"))
}

func TestAPersonZipsTheirFiles(t *testing.T) {
	found, key, _ := filesSetUp(t)
	answer, err := found.Zipping().Folder(person("ada"), "mine-"+key, "")
	testkit.NewCheck(t).Equal("Docs/,Docs/Trip/,note.txt,secret.txt,", zipped(t, answer, err))
}

func TestAPersonZipsAChosenSharedItem(t *testing.T) {
	found, key, _ := filesSetUp(t)
	answer, err := found.Zipping().Many(person("Bea"), "shared-"+key, "", "Note")
	testkit.NewCheck(t).Equal("Note,", zipped(t, answer, err))
}

func TestTheAdminZipsChosenItems(t *testing.T) {
	found, key, root := filesSetUp(t)
	os.Mkdir(filepath.Join(root, "Docs"), 0o755)
	answer, err := found.Zipping().Many(admin(), key, "", "Photos.txt/Docs")
	testkit.NewCheck(t).Equal("Docs/,Photos.txt,", zipped(t, answer, err))
}

func TestAPersonCannotZipADrive(t *testing.T) {
	found, key, _ := filesSetUp(t)
	_, err := found.Zipping().Folder(person("Bea"), key, "")
	testkit.NewCheck(t).True(err != nil)
}

func TestChosenItemsAreCheckedBeforeTheDownload(t *testing.T) {
	check := testkit.NewCheck(t)
	check.Equal("this name is not allowed", refusedMany(t, "", "", ""))
	check.Equal("this folder does not exist", refusedMany(t, "", "", "none.txt"))
	check.Equal("this drive is not shared", refusedMany(t, "0", "", "Photos.txt"))
}
