package drives_test

import (
	"os"
	"path/filepath"
	"testing"

	"wharf/drives"
	"wharf/settings"
	"wharf/testkit"
)

func mirrorFolder(t *testing.T, text string) string {
	folder := t.TempDir()
	os.MkdirAll(filepath.Join(folder, "server-mirrors"), 0o700)
	os.WriteFile(filepath.Join(folder, "server-mirrors", "pairs.json"), []byte(text), 0o600)
	return folder
}

func TestAMirrorUsesTheDriveItNames(t *testing.T) {
	drive := t.TempDir()
	link := filepath.Join(t.TempDir(), "link")
	os.Symlink(drive, link)
	shared := []settings.SharedDrive{{Path: link, Access: "read-only"}}
	pairs := drives.LoadMirrorPairs(mirrorFolder(t, `{"version":1,"pairs":[{"drive":"`+drive+`"}]}`))
	testkit.NewCheck(t).True(pairs.Use(drives.DriveKey{}.Of(link), shared))
	testkit.NewCheck(t).True(!pairs.Use(drives.DriveKey{}.Of(drive), shared))
}

func TestAMirrorOfAnUnsharedDriveUsesItsOwnKey(t *testing.T) {
	pairs := drives.LoadMirrorPairs(mirrorFolder(t, `{"pairs":[{"drive":"/gone/drive"}]}`))
	testkit.NewCheck(t).True(pairs.Use(drives.DriveKey{}.Of("/gone/drive"), nil))
}

func TestMissingOrBrokenMirrorsUseNoDrive(t *testing.T) {
	testkit.NewCheck(t).True(!drives.LoadMirrorPairs(t.TempDir()).Use("x", nil))
	testkit.NewCheck(t).True(!drives.LoadMirrorPairs(mirrorFolder(t, `{`)).Use("x", nil))
}

func TestTheCatalogListsItsSharedDrives(t *testing.T) {
	testkit.NewCheck(t).True(len(catalog().SharedDrives()) > 0)
}
