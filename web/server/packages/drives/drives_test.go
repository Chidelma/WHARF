package drives_test

import (
	"testing"

	"wharf/drives"
	"wharf/settings"
	"wharf/testkit"
	"wharf/volumes"
)

func catalog() drives.Catalog {
	found := settings.ServerSettings{
		SharedDrives: []settings.SharedDrive{
			{Path: "/Volumes/HAVEN", Access: "read-write"},
			{Path: "/Volumes/ATLAS", Access: "read-only"},
			{Path: "/Volumes/GONE", Access: "read-write"},
		},
		People: settings.PeopleSetup{Drives: []string{"/Volumes/HAVEN"}},
	}
	return drives.NewCatalog(found, drives.NewMountCheck([]string{"/Volumes/HAVEN", "/Volumes/ATLAS", "/Volumes/Photos"}))
}

func adminViews() []drives.DriveView {
	space := &volumes.Space{TotalBytes: 1000, FreeBytes: 400}
	return catalog().AdminViews([]volumes.Volume{
		volumes.VolumeAt("/Volumes/Photos", space),
		volumes.VolumeAt("/Volumes/ATLAS", nil),
		volumes.VolumeAt("/Volumes/HAVEN", nil),
	})
}

func TestTheDriveIdComesFromItsPath(t *testing.T) {
	testkit.NewCheck(t).Equal("c546be5efa73b26b", drives.DriveKey{}.Of("/Volumes/HAVEN"))
}

func TestDifferentPathsHaveDifferentIds(t *testing.T) {
	testkit.NewCheck(t).True(drives.DriveKey{}.Of("/a") != drives.DriveKey{}.Of("/b"))
}

func TestAFolderInsideAMountIsMounted(t *testing.T) {
	testkit.NewCheck(t).True(drives.NewMountCheck([]string{"/Volumes/HAVEN"}).Mounted("/Volumes/HAVEN/Photos"))
}

func TestANeighbourWithTheSameStartIsNotMounted(t *testing.T) {
	testkit.NewCheck(t).True(!drives.NewMountCheck([]string{"/Volumes/HAVEN"}).Mounted("/Volumes/HAVEN2"))
}

func TestAParentIsNotMounted(t *testing.T) {
	testkit.NewCheck(t).True(!drives.NewMountCheck([]string{"/Volumes/HAVEN"}).Mounted("/Volumes"))
}

func TestOnlyMountedDrivesAreConnected(t *testing.T) {
	testkit.NewCheck(t).True(len(catalog().Connected()) == 2)
}

func TestEachConnectedDriveHasAVaultsFolder(t *testing.T) {
	testkit.NewCheck(t).Equal("/Volumes/ATLAS/Vaults", catalog().VaultFolders()[1])
}

func TestASharedDriveIsFound(t *testing.T) {
	drive, err := catalog().SharedDrive(drives.DriveKey{}.Of("/Volumes/ATLAS"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("/Volumes/ATLAS", drive.Path)
}

func TestAnUnknownDriveIsNotShared(t *testing.T) {
	_, err := catalog().SharedDrive("0000000000000000")
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestAStoppedDriveIsNotConnected(t *testing.T) {
	_, err := catalog().SharedDrive(drives.DriveKey{}.Of("/Volumes/GONE"))
	testkit.NewCheck(t).Equal("the server is not connected to this network drive now", err.Error())
}

func TestEveryVolumeIsListedForTheAdmin(t *testing.T) {
	views := adminViews()
	testkit.NewCheck(t).True(len(views) == 3)
	testkit.NewCheck(t).Equal("Photos", views[0].Name)
	testkit.NewCheck(t).Equal(views[0].Id, views[0].Drive)
}

func TestTheSpaceIsGivenWhenKnown(t *testing.T) {
	views := adminViews()
	testkit.NewCheck(t).True(*views[0].FreeBytes == 400)
	testkit.NewCheck(t).True(views[1].TotalBytes == nil)
}

func TestSharedAndWritableFollowTheSettings(t *testing.T) {
	views := adminViews()
	testkit.NewCheck(t).True(!views[0].Shared)
	testkit.NewCheck(t).True(views[1].Shared && !views[1].Writable)
	testkit.NewCheck(t).True(views[2].Shared && views[2].Writable)
}

func TestADriveForPeopleIsOpen(t *testing.T) {
	views := adminViews()
	testkit.NewCheck(t).True(views[2].Open && !views[1].Open)
}

func TestOnlyMountedDrivesForPeopleAreListed(t *testing.T) {
	found := catalog().PeopleDrives()
	testkit.NewCheck(t).True(len(found) == 1)
	testkit.NewCheck(t).Equal("/Volumes/HAVEN", found[0])
}

func TestADriveForPeopleIsFound(t *testing.T) {
	drive, err := catalog().PeopleDrive(drives.DriveKey{}.Of("/Volumes/HAVEN"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("/Volumes/HAVEN", drive.Path)
}

func TestADriveClosedForPeopleIsNotShared(t *testing.T) {
	_, err := catalog().PeopleDrive(drives.DriveKey{}.Of("/Volumes/ATLAS"))
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestAnUnknownDriveIsNotSharedWithPeople(t *testing.T) {
	_, err := catalog().PeopleDrive("0000000000000000")
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestHomePlacesComeInPairs(t *testing.T) {
	space := &volumes.Space{TotalBytes: 1000, FreeBytes: 400}
	views := drives.NewHomePlaces(catalog(), []volumes.Volume{volumes.VolumeAt("/Volumes/HAVEN", space)}).Views(true)
	testkit.NewCheck(t).True(len(views) == 2)
	testkit.NewCheck(t).Equal("mine-c546be5efa73b26b", views[0].Id)
	testkit.NewCheck(t).Equal("shared-c546be5efa73b26b", views[1].Id)
	testkit.NewCheck(t).Equal("HAVEN", views[0].DriveName)
	testkit.NewCheck(t).True(*views[0].FreeBytes == 400 && views[0].Vault && views[0].Shared)
}

func TestAHomePlaceWithoutAVolumeHasNoSpace(t *testing.T) {
	views := drives.NewHomePlaces(catalog(), nil).Views(false)
	testkit.NewCheck(t).Equal("HAVEN", views[0].DriveName)
	testkit.NewCheck(t).True(views[0].TotalBytes == nil && !views[0].Vault)
}

func TestAPathHasAnIdAndAName(t *testing.T) {
	testkit.NewCheck(t).Equal(drives.DriveKey{}.Of("/Volumes/HAVEN"), catalog().IdOf("/Volumes/HAVEN"))
	testkit.NewCheck(t).Equal("HAVEN", catalog().NameOf("/Volumes/HAVEN"))
	testkit.NewCheck(t).Equal("/far/drive", catalog().NameOf("/far/drive"))
}

func TestWithoutASettingFilesHaveNoLimit(t *testing.T) {
	testkit.NewCheck(t).True(catalog().Limits().FileBytes == nil)
}
