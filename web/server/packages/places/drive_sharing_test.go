package places_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/drives"
	"wharf/places"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
	"wharf/volumes"
)

func driveSharingSetUp(t *testing.T, text string) (places.Places, string, string) {
	root := t.TempDir()
	folder := t.TempDir()
	file := filepath.Join(folder, "server.json")
	os.WriteFile(file, []byte(strings.ReplaceAll(text, "ROOT", root)), 0o600)
	found, err := settings.Load(file)
	testkit.NewCheck(t).NoError(err)
	list := volumes.NewVolumeList(fixedMounts{paths: []string{root}}, noSpace{}, time.Second)
	return places.New(found, list), root, file
}

func savedText(file string) string {
	data, _ := os.ReadFile(file)
	return string(data)
}

func TestTheAdminSharesAConnectedDrive(t *testing.T) {
	found, root, file := driveSharingSetUp(t, `{"shared_drives":[]}`)
	testkit.NewCheck(t).NoError(found.DriveSharing().Share(admin(), drives.DriveKey{}.Of(root), "read-only"))
	testkit.NewCheck(t).True(strings.Contains(savedText(file), root))
}

func TestDriveSharingIsRefusedWhenItIsWrong(t *testing.T) {
	found, root, _ := driveSharingSetUp(t, `{"shared_drives":[]}`)
	var refused *problem.Forbidden
	var unopened *problem.Unopened
	var missing *problem.NotFound
	key := drives.DriveKey{}.Of(root)
	testkit.NewCheck(t).True(errors.As(found.DriveSharing().Share(person("ada"), key, "read-only"), &refused))
	testkit.NewCheck(t).True(errors.As(found.DriveSharing().Share(admin(), key, "all"), &unopened))
	testkit.NewCheck(t).True(errors.As(found.DriveSharing().Share(admin(), "0123456789abcdef", "read-only"), &missing))
	testkit.NewCheck(t).True(errors.As(found.DriveSharing().Stop(person("ada"), key), &refused))
	testkit.NewCheck(t).True(errors.As(found.DriveSharing().Stop(admin(), key), &missing))
	testkit.NewCheck(t).Equal("this drive is not shared", missing.Message)
}

func TestTheAdminStopsSharingADrive(t *testing.T) {
	found, root, file := driveSharingSetUp(t, `{"shared_drives":[{"path":"ROOT","access":"read-only"}],"people":{"drives":["ROOT"]}}`)
	testkit.NewCheck(t).NoError(found.DriveSharing().Stop(admin(), drives.DriveKey{}.Of(root)))
	testkit.NewCheck(t).True(!strings.Contains(savedText(file), root))
}

func TestAMirroredDriveKeepsBeingShared(t *testing.T) {
	found, root, file := driveSharingSetUp(t, `{"shared_drives":[{"path":"ROOT","access":"read-only"}]}`)
	os.MkdirAll(filepath.Join(filepath.Dir(file), "server-mirrors"), 0o700)
	os.WriteFile(filepath.Join(filepath.Dir(file), "server-mirrors", "pairs.json"), []byte(`{"pairs":[{"drive":"`+root+`"}]}`), 0o600)
	var clash *problem.Conflict
	testkit.NewCheck(t).True(errors.As(found.DriveSharing().Stop(admin(), drives.DriveKey{}.Of(root)), &clash))
	testkit.NewCheck(t).True(strings.Contains(savedText(file), root))
}
