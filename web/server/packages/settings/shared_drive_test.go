package settings_test

import (
	"os"
	"path/filepath"
	"testing"

	"wharf/settings"
	"wharf/testkit"
)

func TestReadWriteIsWritable(t *testing.T) {
	testkit.NewCheck(t).True(settings.SharedDrive{Access: "read-write"}.Writable())
}

func TestReadOnlyIsNotWritable(t *testing.T) {
	testkit.NewCheck(t).True(!settings.SharedDrive{Access: "read-only"}.Writable())
}

func TestTheDrivesAreReadFromTheSettingsFile(t *testing.T) {
	file := filepath.Join(t.TempDir(), "server.json")
	os.WriteFile(file, []byte(`{"shared_drives":[{"path":"/Volumes/HAVEN","access":"read-only"}],"people":{"drives":["/Volumes/HAVEN"]}}`), 0o600)
	found, err := settings.Load(file)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("/Volumes/HAVEN", found.SharedDrives[0].Path)
	testkit.NewCheck(t).Equal("/Volumes/HAVEN", found.People.Drives[0])
}
