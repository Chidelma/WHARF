package drives

import (
	"slices"

	"wharf/problem"
	"wharf/volumes"
)

type ComputerDrives struct {
	volumes volumes.ComputerVolumes
}

func NewComputerDrives(found volumes.ComputerVolumes) ComputerDrives {
	return ComputerDrives{volumes: found}
}

func (ComputerDrives) Prefix() string {
	return "computer-"
}

func (computer ComputerDrives) Views() []DriveView {
	return computer.viewsOf(computer.volumes.Read())
}

func (computer ComputerDrives) Root(key string) (string, error) {
	paths := computer.volumes.MountPaths()
	return computer.pathAt(paths, slices.IndexFunc(paths, computer.hasKey(key)))
}

func (computer ComputerDrives) viewsOf(found []volumes.Volume) []DriveView {
	views := make([]DriveView, 0, len(found))
	for _, volume := range found {
		views = append(views, computer.viewOf(volume))
	}
	return views
}

func (computer ComputerDrives) viewOf(volume volumes.Volume) DriveView {
	key := DriveKey{}.Of(volume.Path)
	total, free := Catalog{}.spaceOf(volume.Space)
	return DriveView{
		Id: computer.Prefix() + key, Name: volume.Name, Path: volume.Path, Drive: key, DriveName: volume.Name,
		TotalBytes: total, FreeBytes: free, Machine: true,
	}
}

func (ComputerDrives) hasKey(key string) func(string) bool {
	return func(path string) bool { return DriveKey{}.Of(path) == key }
}

func (ComputerDrives) pathAt(paths []string, index int) (string, error) {
	if index < 0 {
		return "", problem.Messages{}.NoSuchDrive()
	}
	return paths[index], nil
}
