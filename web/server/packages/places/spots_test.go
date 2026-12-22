package places_test

import (
	"errors"
	"io"
	"os"
	"path/filepath"
	"testing"

	"wharf/drives"
	"wharf/places"
	"wharf/preview"
	"wharf/problem"
	"wharf/testkit"
)

func noteShare(key string) string {
	return `{"shares":[{"id":"2","label":"Note","place":{"owner":"ada","drive":"` + key + `","path":"note.txt"},"people":{"bea":"view"}}]}`
}

func filesSetUp(t *testing.T) (places.Places, string, string) {
	root := t.TempDir()
	found, key := sharingSetUpAt(t, root, "read-write", noteShare(drives.DriveKey{}.Of(root)))
	os.WriteFile(filepath.Join(root, "Photos.txt"), []byte("admin text"), 0o644)
	os.WriteFile(filepath.Join(root, "Vaults", "ada", "note.txt"), []byte("ada note"), 0o644)
	os.WriteFile(filepath.Join(root, "Vaults", "ada", "secret.txt"), []byte("hidden"), 0o644)
	return found, key, root
}

func TestTheAdminReadsADriveFile(t *testing.T) {
	found, key, _ := filesSetUp(t)
	view, err := found.Spots().Text(admin(), key, "Photos.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("admin text", view.Text)
}

func TestTheAdminCannotReadTheVaults(t *testing.T) {
	found, key, _ := filesSetUp(t)
	_, err := found.Spots().Text(admin(), key, "Vaults/ada/note.txt")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAPersonCannotReadADriveFile(t *testing.T) {
	found, key, _ := filesSetUp(t)
	_, err := found.Spots().File(person("Bea"), key, "Photos.txt", preview.WantedFile{})
	var refused *problem.Forbidden
	testkit.NewCheck(t).True(errors.As(err, &refused))
}

func TestAnUnknownDriveFileIsNotShared(t *testing.T) {
	found, _, _ := filesSetUp(t)
	_, err := found.Spots().File(admin(), "0000000000000000", "a.txt", preview.WantedFile{})
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestABadFilePathIsRefused(t *testing.T) {
	found, key, _ := filesSetUp(t)
	_, err := found.Spots().Text(admin(), key, "a/../b")
	var bad *problem.BadRequest
	testkit.NewCheck(t).True(errors.As(err, &bad))
}

func TestAPersonReadsTheirOwnFile(t *testing.T) {
	found, key, _ := filesSetUp(t)
	response, err := found.Spots().File(person("ada"), "mine-"+key, "note.txt", preview.WantedFile{})
	testkit.NewCheck(t).NoError(err)
	data, _ := io.ReadAll(response.Body)
	testkit.NewCheck(t).Equal("ada note", string(data))
}

func TestMyFilesFilesNeedAKnownDrive(t *testing.T) {
	found, _, _ := filesSetUp(t)
	_, err := found.Spots().Text(person("ada"), "mine-0000000000000000", "note.txt")
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestAPersonReadsASharedFile(t *testing.T) {
	found, key, _ := filesSetUp(t)
	view, err := found.Spots().Text(person("Bea"), "shared-"+key, "Note")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("ada note", view.Text)
}

func TestTheSharedListIsNotAFile(t *testing.T) {
	found, key, _ := filesSetUp(t)
	_, err := found.Spots().Text(person("Bea"), "shared-"+key, "")
	testkit.NewCheck(t).Equal("Open one of the shared folders first. Nothing can be added next to them", err.Error())
}

func TestSharedFilesNeedAKnownDrive(t *testing.T) {
	found, _, _ := filesSetUp(t)
	_, err := found.Spots().Text(person("Bea"), "shared-0000000000000000", "Note")
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestABrokenShareBookStopsSharedFiles(t *testing.T) {
	root := t.TempDir()
	found, key := sharingSetUpAt(t, root, "read-write", "{")
	_, err := found.Spots().Text(person("Bea"), "shared-"+key, "Note")
	var broken *problem.Unreadable
	testkit.NewCheck(t).True(errors.As(err, &broken))
}

func TestOnlyTheAdminOpensABucket(t *testing.T) {
	found, _, _ := filesSetUp(t)
	refused := &problem.Forbidden{}
	_, textErr := found.Spots().Text(person("ada"), "bucket-x", "a.txt")
	_, fileErr := found.Spots().File(person("ada"), "bucket-x", "a.txt", preview.WantedFile{})
	_, itemsErr := found.Items(person("ada"), "bucket-x", "")
	testkit.NewCheck(t).True(errors.As(textErr, &refused) && errors.As(fileErr, &refused) && errors.As(itemsErr, &refused))
}

func TestAnUnknownBucketIsNotShared(t *testing.T) {
	found, _, _ := filesSetUp(t)
	missing := &problem.NotFound{}
	_, textErr := found.Spots().Text(admin(), "bucket-x", "a.txt")
	_, fileErr := found.Spots().File(admin(), "bucket-x", "a.txt", preview.WantedFile{})
	_, itemsErr := found.Items(admin(), "bucket-x", "")
	testkit.NewCheck(t).True(errors.As(textErr, &missing) && errors.As(fileErr, &missing) && errors.As(itemsErr, &missing))
}

func TestABadPathInABucketIsRefused(t *testing.T) {
	found, _, _ := filesSetUp(t)
	_, err := found.Spots().Text(admin(), "bucket-x", "../a")
	testkit.NewCheck(t).Equal("this path is not allowed", err.Error())
}
