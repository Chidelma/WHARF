package drives

import (
	"path/filepath"
	"slices"

	"wharf/settings"
	"wharf/volumes"
)

type HomePlaces struct {
	catalog Catalog
	volumes []volumes.Volume
}

func NewHomePlaces(catalog Catalog, found []volumes.Volume) HomePlaces {
	return HomePlaces{catalog: catalog, volumes: found}
}

func (HomePlaces) minePrefix() string {
	return "mine-"
}

func (HomePlaces) sharedPrefix() string {
	return "shared-"
}

func (places HomePlaces) Views(vault bool) []DriveView {
	views := []DriveView{}
	for _, drive := range places.catalog.PeopleSharedDrives() {
		views = append(views, places.pair(drive, vault)...)
	}
	return views
}

func (places HomePlaces) pair(drive settings.SharedDrive, vault bool) []DriveView {
	base := places.base(drive, vault)
	mine, shared := base, base
	mine.Id, mine.Name, mine.Place = places.minePrefix()+base.Drive, "My files", "mine"
	shared.Id, shared.Name, shared.Place = places.sharedPrefix()+base.Drive, "Shared", "shared"
	return []DriveView{mine, shared}
}

func (places HomePlaces) base(drive settings.SharedDrive, vault bool) DriveView {
	volume := places.volumeOf(drive.Path)
	total, free := places.catalog.spaceOf(volume.Space)
	return DriveView{
		Drive: DriveKey{}.Of(drive.Path), DriveName: volume.Name, TotalBytes: total, FreeBytes: free,
		Shared: true, Writable: drive.Writable(), Vault: vault,
	}
}

func (places HomePlaces) volumeOf(path string) volumes.Volume {
	index := slices.IndexFunc(places.volumes, func(volume volumes.Volume) bool {
		return volume.Path == path
	})
	if index < 0 {
		return volumes.Volume{Name: filepath.Base(path), Path: path}
	}
	return places.volumes[index]
}
