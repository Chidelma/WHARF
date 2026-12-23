package browse_test

import (
	"os"
	"path/filepath"
	"testing"

	"wharf/browse"
	"wharf/testkit"
)

func TestAVaultIsCoveredAndHiddenThroughALink(t *testing.T) {
	drive, other := t.TempDir(), t.TempDir()
	testkit.NewCheck(t).NoError(os.MkdirAll(filepath.Join(drive, "Vaults", "ada"), 0o755))
	testkit.NewCheck(t).NoError(os.MkdirAll(filepath.Join(other, "Vaults"), 0o755))
	testkit.NewCheck(t).NoError(os.Symlink(drive, filepath.Join(other, "link")))
	private := browse.NewPrivateFolders([]string{filepath.Join(drive, "Vaults")})
	testkit.NewCheck(t).True(private.Covers(other, "link/Vaults/ada"))
	testkit.NewCheck(t).True(private.Hides(filepath.Join(other, "link", "Vaults")))
	testkit.NewCheck(t).True(!private.Hides(filepath.Join(other, "Vaults")))
}
