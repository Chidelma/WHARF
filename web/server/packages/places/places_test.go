package places_test

import (
	"archive/zip"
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
	found := settings.ServerSettings{
		SharedDrives: []settings.SharedDrive{{Path: root, Access: access}},
		People:       settings.PeopleSetup{Drives: []string{root}},
	}
	list := volumes.NewVolumeList(fixedMounts{paths: []string{root}}, noSpace{}, time.Second)
	return places.New(found, list), drives.DriveKey{}.Of(root)
}

func admin() places.Visitor {
	return places.Visitor{Roles: []string{"Admin"}}
}

func person(name string) places.Visitor {
	return places.Visitor{Name: name, Roles: []string{"Person"}}
}

func TestTheAdminSeesTheDrives(t *testing.T) {
	found, _ := setUp(t, "read-write")
	views := found.Drives(admin())
	testkit.NewCheck(t).True(len(views) == 1)
	testkit.NewCheck(t).True(views[0].Shared)
}

func TestAPersonSeesNoAdminDrives(t *testing.T) {
	found, _ := setUp(t, "read-write")
	testkit.NewCheck(t).True(len(found.Drives(places.Visitor{Roles: []string{"Person"}})) == 0)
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
	_, err := found.Items(places.Visitor{Roles: []string{"Person"}}, id, "")
	var refused *problem.Forbidden
	testkit.NewCheck(t).True(errors.As(err, &refused))
}

func TestABadPathIsRefusedFirst(t *testing.T) {
	found, id := setUp(t, "read-write")
	_, err := found.Items(person("ada"), id, "../x")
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

func TestAPersonSeesMyFilesAndShared(t *testing.T) {
	found, id := setUp(t, "read-write")
	views := found.Drives(person("ada"))
	testkit.NewCheck(t).True(len(views) == 2)
	testkit.NewCheck(t).Equal("mine-"+id, views[0].Id)
	testkit.NewCheck(t).Equal("Shared", views[1].Name)
	testkit.NewCheck(t).True(views[0].Vault && views[0].Writable)
}

func TestANamedAdminSeesMyFilesThenTheDrives(t *testing.T) {
	found, _ := setUp(t, "read-write")
	views := found.Drives(places.Visitor{Name: "ada", Roles: []string{"Admin"}})
	testkit.NewCheck(t).True(len(views) == 3)
	testkit.NewCheck(t).True(!views[0].Vault)
	testkit.NewCheck(t).Equal("mine", views[0].Place)
}

func TestAPersonOpensTheirVault(t *testing.T) {
	found, id := setUp(t, "read-write")
	view, err := found.Items(person("bea"), "mine-"+id, "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(view.Items) == 0)
	testkit.NewCheck(t).True(!view.ReadOnly)
}

func TestMyFilesOnAReadOnlyDriveAreReadOnly(t *testing.T) {
	found, id := setUp(t, "read-only")
	view, _ := found.Items(person("ada"), "mine-"+id, "")
	testkit.NewCheck(t).True(view.ReadOnly)
}

func TestMyFilesNeedAName(t *testing.T) {
	found, id := setUp(t, "read-write")
	_, err := found.Items(places.Visitor{Roles: []string{"Admin"}}, "mine-"+id, "")
	var refused *problem.Unauthorized
	testkit.NewCheck(t).True(errors.As(err, &refused))
}

func TestAVaultThatCannotBeMadeIsReported(t *testing.T) {
	found, id := setUp(t, "read-write")
	_, err := found.Items(person("a/b"), "mine-"+id, "")
	var broken *problem.Unreadable
	testkit.NewCheck(t).True(errors.As(err, &broken))
}

func TestMyFilesOnAnUnknownDriveAreNotShared(t *testing.T) {
	found, _ := setUp(t, "read-write")
	_, err := found.Items(person("ada"), "mine-0000000000000000", "")
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestTheSharedListIsEmptyWithoutShares(t *testing.T) {
	found, id := setUp(t, "read-write")
	view, err := found.Items(person("ada"), "shared-"+id, "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(view.ReadOnly && len(view.Items) == 0)
}

func TestASharedFolderWithoutSharesDoesNotExist(t *testing.T) {
	found, id := setUp(t, "read-write")
	_, err := found.Items(person("ada"), "shared-"+id, "Trip")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestTheSharedListNeedsADriveForPeople(t *testing.T) {
	found, _ := setUp(t, "read-write")
	_, err := found.Items(person("ada"), "shared-0000000000000000", "")
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func tripShare(key string) string {
	return `{"shares":[{"id":"1","label":"Trip","place":{"owner":"ada","drive":"` + key + `","path":"Docs/Trip"},"people":{"bea":"edit"}}]}`
}

func sharedSetUp(t *testing.T, access string) (places.Places, string) {
	root := t.TempDir()
	key := drives.DriveKey{}.Of(root)
	found, _ := sharingSetUpAt(t, root, access, tripShare(key))
	return found, key
}

func sharingSetUpAt(t *testing.T, root string, access string, shares string) (places.Places, string) {
	folder := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Vaults", "ada", "Docs", "Trip"), 0o755)
	os.WriteFile(filepath.Join(folder, "accounts.json"), []byte(`{"accounts":[{"name":"ada"},{"name":"Bea"}]}`), 0o600)
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte(shares), 0o600)
	found := settings.ServerSettings{
		SharedDrives: []settings.SharedDrive{{Path: root, Access: access}},
		People:       settings.PeopleSetup{Drives: []string{root}},
		Folder:       folder,
	}
	list := volumes.NewVolumeList(fixedMounts{paths: []string{root}}, noSpace{}, time.Second)
	return places.New(found, list), drives.DriveKey{}.Of(root)
}

func TestAPersonSeesWhatWasSharedWithThem(t *testing.T) {
	found, key := sharedSetUp(t, "read-write")
	view, err := found.Items(person("Bea"), "shared-"+key, "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Trip", view.Items[0].Name)
	testkit.NewCheck(t).Equal("ada", view.Shares["Trip"].Owner)
}

func TestASharedFolderWithEditOpensWritable(t *testing.T) {
	found, key := sharedSetUp(t, "read-write")
	view, err := found.Items(person("Bea"), "shared-"+key, "Trip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(!view.ReadOnly)
}

func TestASharedFolderOnAReadOnlyDriveIsReadOnly(t *testing.T) {
	found, key := sharedSetUp(t, "read-only")
	view, _ := found.Items(person("Bea"), "shared-"+key, "Trip")
	testkit.NewCheck(t).True(view.ReadOnly)
}

func TestTheOwnerSeesTheMarkInMyFiles(t *testing.T) {
	found, key := sharedSetUp(t, "read-write")
	view, err := found.Items(person("ada"), "mine-"+key, "Docs")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("edit", view.Shares["Trip"].Level)
}

func TestMyFilesOnAReadOnlyDriveHaveNoMarks(t *testing.T) {
	found, key := sharedSetUp(t, "read-only")
	view, _ := found.Items(person("ada"), "mine-"+key, "Docs")
	testkit.NewCheck(t).True(len(view.Shares) == 0)
}

func TestABrokenSharesFileIsReported(t *testing.T) {
	root := t.TempDir()
	found, key := sharingSetUpAt(t, root, "read-write", "{")
	_, err := found.Items(person("ada"), "mine-"+key, "")
	var broken *problem.Unreadable
	testkit.NewCheck(t).True(errors.As(err, &broken))
	_, err = found.Items(person("Bea"), "shared-"+key, "")
	testkit.NewCheck(t).True(errors.As(err, &broken))
}

func TestAMissingFolderInMyFilesIsNotFound(t *testing.T) {
	found, key := sharedSetUp(t, "read-write")
	_, err := found.Items(person("ada"), "mine-"+key, "nothing")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func addZip(path string) {
	file, _ := os.Create(path)
	writer := zip.NewWriter(file)
	writer.Create("day1/a.jpg")
	writer.Close()
	file.Close()
}

func TestTheAdminOpensAZipReadOnly(t *testing.T) {
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Photos"), 0o755)
	found, key := sharingSetUpAt(t, root, "read-write", `{"shares":[]}`)
	addZip(filepath.Join(root, "Photos", "trip.zip"))
	view, err := found.Items(admin(), key, "Photos/trip.zip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("day1", view.Items[0].Name)
	testkit.NewCheck(t).True(view.Archive && view.ReadOnly)
}

func TestAPersonOpensAZipInMyFiles(t *testing.T) {
	root := t.TempDir()
	found, key := sharingSetUpAt(t, root, "read-write", `{"shares":[]}`)
	addZip(filepath.Join(root, "Vaults", "ada", "trip.zip"))
	view, err := found.Items(person("ada"), "mine-"+key, "trip.zip/day1")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("a.jpg", view.Items[0].Name)
	testkit.NewCheck(t).True(view.ReadOnly && len(view.Shares) == 0)
}

func TestASharedZipIsReadOnlyEvenWithEdit(t *testing.T) {
	root := t.TempDir()
	key := drives.DriveKey{}.Of(root)
	shares := `{"shares":[{"id":"1","label":"Trip","place":{"owner":"ada","drive":"` + key + `","path":"trip.zip"},"people":{"bea":"edit"}}]}`
	found, _ := sharingSetUpAt(t, root, "read-write", shares)
	addZip(filepath.Join(root, "Vaults", "ada", "trip.zip"))
	view, err := found.Items(person("Bea"), "shared-"+key, "Trip/day1")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Trip/day1", view.Path)
	testkit.NewCheck(t).True(view.ReadOnly && view.Archive)
}
