package volumes_test

import (
	"strings"
	"testing"
	"time"

	"wharf/testkit"
	"wharf/volumes"
)

func TestTheTopDiskHasItsOwnName(t *testing.T) {
	mounts := fixedMounts{paths: []string{"/", "/Volumes/Spare"}}
	computer := volumes.NewComputerVolumes(mounts, fixedSpace{}, time.Second, "Main disk")
	found := computer.Read()
	testkit.NewCheck(t).Equal("Main disk", found[0].Name)
	testkit.NewCheck(t).Equal("Spare", found[1].Name)
	testkit.NewCheck(t).True(len(computer.MountPaths()) == 2)
}

func TestOnlyDisksOfTheComputerAreListed(t *testing.T) {
	table := "a / ext4 rw\nb /mnt/My\\040disk vfat rw\nc /boot/efi vfat rw\nd /var/lib/docker ext4 rw\ne /proc proc rw\nf /bootleg ext4 rw\nshort"
	paths := volumes.LinuxTable{}.ComputerPaths(table)
	testkit.NewCheck(t).Equal("/,/mnt/My disk,/bootleg", strings.Join(paths, ","))
}
