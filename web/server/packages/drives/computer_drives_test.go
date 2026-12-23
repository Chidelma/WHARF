package drives_test

import (
	"errors"
	"strings"
	"testing"
	"time"

	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
	"wharf/volumes"
)

type disks struct {
	paths []string
}

func (held disks) Mounts() []string {
	return held.paths
}

func (held disks) SpaceOf(string) *volumes.Space {
	return &volumes.Space{TotalBytes: 9, FreeBytes: 4}
}

func computerOf(paths ...string) drives.ComputerDrives {
	held := disks{paths: paths}
	return drives.NewComputerDrives(volumes.NewComputerVolumes(held, held, time.Second, "Main disk"))
}

func TestEveryDiskOfTheComputerIsAReadOnlyDrive(t *testing.T) {
	views := computerOf("/").Views()
	testkit.NewCheck(t).True(len(views) == 1)
	testkit.NewCheck(t).Equal("computer-"+drives.DriveKey{}.Of("/"), views[0].Id)
	testkit.NewCheck(t).Equal("Main disk", views[0].Name)
	testkit.NewCheck(t).True(views[0].Machine && !views[0].Writable && !views[0].Shared && *views[0].FreeBytes == 4)
}

func TestADiskIsFoundByItsKey(t *testing.T) {
	computer := computerOf("/", "/Volumes/Spare")
	path, err := computer.Root(drives.DriveKey{}.Of("/Volumes/Spare"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("/Volumes/Spare", path)
	_, err = computer.Root("no such key")
	var missing *problem.NotFound
	testkit.NewCheck(t).True(errors.As(err, &missing))
}

func TestTheKnownDrivesAreThePeopleAndSharedDrives(t *testing.T) {
	found := settings.ServerSettings{People: settings.PeopleSetup{Drives: []string{"/a"}}, SharedDrives: []settings.SharedDrive{{Path: "/b"}}}
	known := drives.NewCatalog(found, drives.NewMountCheck(nil)).KnownDrives()
	testkit.NewCheck(t).Equal("/a,/b", strings.Join(known, ","))
}
