package drives

import (
	"path/filepath"
	"slices"

	"wharf/problem"
	"wharf/settings"
	"wharf/volumes"
)

type Catalog struct {
	settings settings.ServerSettings
	check    MountCheck
}

func NewCatalog(found settings.ServerSettings, check MountCheck) Catalog {
	return Catalog{settings: found, check: check}
}

func (Catalog) vaultsName() string {
	return "Vaults"
}

func (catalog Catalog) Connected() []settings.SharedDrive {
	connected := []settings.SharedDrive{}
	for _, drive := range catalog.settings.SharedDrives {
		connected = append(connected, catalog.ifMounted(drive)...)
	}
	return connected
}

func (catalog Catalog) ifMounted(drive settings.SharedDrive) []settings.SharedDrive {
	if !catalog.check.Mounted(drive.Path) {
		return []settings.SharedDrive{}
	}
	return []settings.SharedDrive{drive}
}

func (catalog Catalog) VaultFolders() []string {
	folders := []string{}
	for _, drive := range catalog.Connected() {
		folders = append(folders, filepath.Join(drive.Path, catalog.vaultsName()))
	}
	return folders
}

func (catalog Catalog) SharedDrive(id string) (settings.SharedDrive, error) {
	index := slices.IndexFunc(catalog.settings.SharedDrives, func(drive settings.SharedDrive) bool {
		return DriveKey{}.Of(drive.Path) == id
	})
	if index < 0 {
		return settings.SharedDrive{}, problem.Messages{}.NotShared()
	}
	return catalog.mountedDrive(catalog.settings.SharedDrives[index])
}

func (catalog Catalog) mountedDrive(drive settings.SharedDrive) (settings.SharedDrive, error) {
	if !catalog.check.Mounted(drive.Path) {
		return settings.SharedDrive{}, problem.Messages{}.NoSuchDrive()
	}
	return drive, nil
}

func (catalog Catalog) AdminViews(found []volumes.Volume) []DriveView {
	views := make([]DriveView, 0, len(found))
	for _, volume := range found {
		views = append(views, catalog.viewOf(volume))
	}
	return views
}

func (catalog Catalog) viewOf(volume volumes.Volume) DriveView {
	key := DriveKey{}.Of(volume.Path)
	shared := catalog.sharedEntry(volume.Path)
	total, free := catalog.spaceOf(volume.Space)
	return DriveView{
		Id: key, Name: volume.Name, Path: volume.Path, Drive: key, DriveName: volume.Name,
		Open:       slices.Contains(catalog.settings.People.Drives, volume.Path),
		TotalBytes: total, FreeBytes: free,
		Shared: len(shared) > 0, Writable: slices.ContainsFunc(shared, settings.SharedDrive.Writable),
	}
}

func (catalog Catalog) sharedEntry(path string) []settings.SharedDrive {
	index := slices.IndexFunc(catalog.settings.SharedDrives, func(drive settings.SharedDrive) bool {
		return drive.Path == path
	})
	if index < 0 {
		return []settings.SharedDrive{}
	}
	return catalog.settings.SharedDrives[index : index+1]
}

func (Catalog) spaceOf(space *volumes.Space) (*uint64, *uint64) {
	if space == nil {
		return nil, nil
	}
	return &space.TotalBytes, &space.FreeBytes
}
