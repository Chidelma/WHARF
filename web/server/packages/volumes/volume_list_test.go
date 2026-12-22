package volumes_test

import (
	"os"
	"testing"
	"time"

	"wharf/testkit"
	"wharf/volumes"
)

type fixedMounts struct {
	paths []string
}

func (mounts fixedMounts) NetworkMounts() []string {
	return mounts.paths
}

type fixedSpace struct {
	slow string
}

func (space fixedSpace) SpaceOf(path string) *volumes.Space {
	if path == space.slow {
		time.Sleep(time.Second)
	}
	return &volumes.Space{TotalBytes: 1000, FreeBytes: 400}
}

func listOf(paths ...string) volumes.VolumeList {
	return volumes.NewVolumeList(fixedMounts{paths: paths}, fixedSpace{slow: "/Volumes/SLOW"}, 100*time.Millisecond)
}

func TestEveryMountIsAVolume(t *testing.T) {
	found := listOf("/Volumes/A", "/Volumes/Photos").Read()
	testkit.NewCheck(t).True(len(found) == 2)
	testkit.NewCheck(t).Equal("Photos", found[1].Name)
	testkit.NewCheck(t).Equal("/Volumes/Photos", found[1].Path)
}

func TestTheSpaceIsGiven(t *testing.T) {
	found := listOf("/Volumes/A").Read()
	testkit.NewCheck(t).True(found[0].Space.FreeBytes == 400)
}

func TestASlowDriveHasNoSpace(t *testing.T) {
	found := listOf("/Volumes/SLOW").Read()
	testkit.NewCheck(t).True(found[0].Space == nil)
}

func TestTheMountPathsAreGiven(t *testing.T) {
	testkit.NewCheck(t).True(len(listOf("/Volumes/A").MountPaths()) == 1)
}

func TestTheSystemListAnswers(t *testing.T) {
	testkit.NewCheck(t).True(volumes.SystemVolumes().Read() != nil)
}

func TestTheSystemSpaceOfTheTempFolderIsKnown(t *testing.T) {
	testkit.NewCheck(t).True(volumes.SystemSpace{}.SpaceOf(os.TempDir()).TotalBytes > 0)
}

func TestTheSystemSpaceOfAMissingFolderIsUnknown(t *testing.T) {
	testkit.NewCheck(t).True(volumes.SystemSpace{}.SpaceOf("/no/such/folder/here") == nil)
}
