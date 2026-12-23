package browse_test

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"syscall"
	"testing"

	"wharf/browse"
	"wharf/testkit"
)

func vaultOnDisk(t *testing.T) (browse.PrivateFolders, string) {
	drive, err := filepath.EvalSymlinks(t.TempDir())
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).NoError(os.MkdirAll(filepath.Join(drive, "Vaults", "ada"), 0o755))
	testkit.NewCheck(t).NoError(os.MkdirAll(filepath.Join(drive, "Docs"), 0o755))
	return browse.NewPrivateFolders([]string{filepath.Join(drive, "Vaults")}).WithSystemAreas(), drive
}

func TestAVaultIsCoveredThroughTheDataVolume(t *testing.T) {
	private, drive := vaultOnDisk(t)
	other := strings.TrimPrefix(filepath.Join("/System/Volumes/Data", drive), "/")
	_, err := os.Stat(filepath.Join("/", other, "Vaults", "ada"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(private.Covers("/", filepath.Join(other, "Vaults", "ada")))
	testkit.NewCheck(t).True(private.Hides(filepath.Join("/", other, "Vaults")))
	testkit.NewCheck(t).True(!private.Covers("/", filepath.Join(other, "Docs")))
	testkit.NewCheck(t).True(!private.Hides(filepath.Join("/", other, "Docs")))
}

func TestThePathsBuiltIntoMacosAreClosed(t *testing.T) {
	private, drive := vaultOnDisk(t)
	var found syscall.Stat_t
	testkit.NewCheck(t).NoError(syscall.Stat(filepath.Join(drive, "Vaults", "ada"), &found))
	numbered := fmt.Sprintf(".vol/%d/%d", found.Dev, found.Ino)
	for _, path := range []string{numbered, filepath.Join(".nofollow", drive), filepath.Join(".resolve/1", drive), "dev/zero"} {
		testkit.NewCheck(t).True(private.Covers("/", path))
	}
	for _, name := range []string{"/.vol", "/.nofollow", "/.resolve", "/dev"} {
		testkit.NewCheck(t).True(private.Hides(name))
	}
}
