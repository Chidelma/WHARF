package places_test

import (
	"errors"
	"os"
	"path/filepath"
	"testing"
	"time"

	"wharf/drives"
	"wharf/places"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
	"wharf/volumes"
)

type fixedMounts struct {
	paths []string
}

func (mounts fixedMounts) NetworkMounts() []string {
	return mounts.paths
}

type noSpace struct{}

func (noSpace) SpaceOf(path string) *volumes.Space {
	return nil
}

func setUp(t *testing.T, access string) (places.Places, string) {
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Vaults", "ada"), 0o755)
	os.MkdirAll(filepath.Join(root, "Photos"), 0o755)
	found := settings.ServerSettings{SharedDrives: []settings.SharedDrive{{Path: root, Access: access}}}
	list := volumes.NewVolumeList(fixedMounts{paths: []string{root}}, noSpace{}, time.Second)
	return places.New(found, list), drives.DriveKey{}.Of(root)
}

func admin() []string {
	return []string{"Admin"}
}

func TestTheAdminSeesTheDrives(t *testing.T) {
	found, _ := setUp(t, "read-write")
	views := found.Drives(admin())
	testkit.NewCheck(t).True(len(views) == 1)
	testkit.NewCheck(t).True(views[0].Shared)
}

func TestAPersonSeesNoAdminDrives(t *testing.T) {
	found, _ := setUp(t, "read-write")
	testkit.NewCheck(t).True(len(found.Drives([]string{"Person"})) == 0)
}

func TestTheAdminOpensASharedDrive(t *testing.T) {
	found, id := setUp(t, "read-write")
	view, err := found.Items(admin(), id, "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(view.Items) == 1)
	testkit.NewCheck(t).Equal("Photos", view.Items[0].Name)
	testkit.NewCheck(t).True(!view.ReadOnly)
}

func TestAReadOnlyDriveListsAsReadOnly(t *testing.T) {
	found, id := setUp(t, "read-only")
	view, _ := found.Items(admin(), id, "")
	testkit.NewCheck(t).True(view.ReadOnly)
}

func TestTheAdminCannotOpenTheVaultsFolder(t *testing.T) {
	found, id := setUp(t, "read-write")
	_, err := found.Items(admin(), id, "Vaults/ada")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAPersonCannotOpenADrive(t *testing.T) {
	found, id := setUp(t, "read-write")
	_, err := found.Items([]string{"Person"}, id, "")
	var refused *problem.Forbidden
	testkit.NewCheck(t).True(errors.As(err, &refused))
}

func TestABadPathIsRefusedFirst(t *testing.T) {
	found, id := setUp(t, "read-write")
	_, err := found.Items([]string{"Person"}, id, "../x")
	testkit.NewCheck(t).Equal("this path is not allowed", err.Error())
}

func TestAnUnknownDriveIsNotShared(t *testing.T) {
	found, _ := setUp(t, "read-write")
	_, err := found.Items(admin(), "0000000000000000", "")
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestWithoutSettingsTheSetupFails(t *testing.T) {
	os.Unsetenv("WHARF_CONFIG")
	_, err := places.FromEnvironment()
	testkit.NewCheck(t).True(err != nil)
}
