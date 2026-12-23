package volumes

import "time"

type ComputerVolumes struct {
	list    VolumeList
	topName string
}

func NewComputerVolumes(mounts MountSource, space SpaceSource, wait time.Duration, topName string) ComputerVolumes {
	return ComputerVolumes{list: NewVolumeList(mounts, space, wait), topName: topName}
}

func SystemComputerVolumes() ComputerVolumes {
	mounts := ComputerMounts{}
	return NewComputerVolumes(mounts, SystemSpace{}, SystemVolumes().wait, mounts.TopName())
}

func (ComputerVolumes) top() string {
	return "/"
}

func (computer ComputerVolumes) MountPaths() []string {
	return computer.list.MountPaths()
}

func (computer ComputerVolumes) Read() []Volume {
	return computer.allNamed(computer.list.Read())
}

func (computer ComputerVolumes) allNamed(found []Volume) []Volume {
	for index := range found {
		found[index] = computer.named(found[index])
	}
	return found
}

func (computer ComputerVolumes) named(volume Volume) Volume {
	if volume.Path == computer.top() {
		volume.Name = computer.topName
	}
	return volume
}
