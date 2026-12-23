package volumes

import (
	"os"
	"slices"
	"testing"

	"wharf/testkit"
)

func TestTheSystemDiskIsOneOfTheComputerDisks(t *testing.T) {
	testkit.NewCheck(t).True(slices.Contains(ComputerMounts{}.Mounts(), "/"))
	testkit.NewCheck(t).True(ComputerMounts{}.TopName() != "")
	testkit.NewCheck(t).True(slices.Contains(SystemComputerVolumes().MountPaths(), "/"))
}

func TestHiddenAndNetworkDisksAreLeftOut(t *testing.T) {
	mounts := ComputerMounts{}
	local, hidden := SystemMounts{}.localFlag(), SystemMounts{}.hiddenFlag()
	testkit.NewCheck(t).True(len(mounts.diskPath(local, "/Volumes/Spare")) == 1)
	testkit.NewCheck(t).True(len(mounts.diskPath(local|hidden, "/Volumes/Spare")) == 0)
	testkit.NewCheck(t).True(len(mounts.diskPath(0, "/Volumes/Share")) == 0)
	testkit.NewCheck(t).True(len(mounts.diskPath(local, "/System/Volumes/Data")) == 0)
}

func TestWithoutANameForTheTopDiskTheUsualOneIsUsed(t *testing.T) {
	testkit.NewCheck(t).Equal("Macintosh HD", ComputerMounts{}.nameAt([]os.DirEntry{}, -1))
}
