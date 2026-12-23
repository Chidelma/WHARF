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

func (catalog Catalog) Limits() settings.PeopleLimits {
	return catalog.settings.People.Limits
}

func (catalog Catalog) ifMounted(drive settings.SharedDrive) []settings.SharedDrive {
	if !catalog.check.Mounted(drive.Path) {
		return []settings.SharedDrive{}
	}
	return []settings.SharedDrive{drive}
}

func (catalog Catalog) KnownDrives() []string {
	known := slices.Clone(catalog.settings.People.Drives)
	for _, drive := range catalog.settings.SharedDrives {
		known = append(known, drive.Path)
	}
	return known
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

func (catalog Catalog) PeopleDrives() []string {
	found := []string{}
	for _, drive := range catalog.PeopleSharedDrives() {
		found = append(found, drive.Path)
	}
	return found
}

func (catalog Catalog) PeopleSharedDrives() []settings.SharedDrive {
	found := []settings.SharedDrive{}
	for _, drive := range catalog.Connected() {
		found = append(found, catalog.openDrive(drive)...)
	}
	return found
}

func (catalog Catalog) openDrive(drive settings.SharedDrive) []settings.SharedDrive {
	if len(catalog.ifOpen(drive.Path)) == 0 {
		return []settings.SharedDrive{}
	}
	return []settings.SharedDrive{drive}
}

func (catalog Catalog) ifOpen(path string) []string {
	if !slices.Contains(catalog.settings.People.Drives, path) {
		return []string{}
	}
	return []string{path}
}

func (catalog Catalog) PeopleDrive(key string) (settings.SharedDrive, error) {
	drive, err := catalog.SharedDrive(key)
	if err != nil {
		return drive, err
	}
	return drive, catalog.openCheck(drive.Path)
}

func (catalog Catalog) openCheck(path string) error {
	if len(catalog.ifOpen(path)) == 0 {
		return problem.Messages{}.NotShared()
	}
	return nil
}

func (catalog Catalog) IdOf(path string) string {
	return MirrorPairs{}.idOf(path, catalog.settings.SharedDrives)
}

func (catalog Catalog) NameOf(path string) string {
	key := catalog.IdOf(path)
	index := slices.IndexFunc(catalog.settings.SharedDrives, func(drive settings.SharedDrive) bool {
		return DriveKey{}.Of(drive.Path) == key
	})
	if index < 0 {
		return path
	}
	return filepath.Base(catalog.settings.SharedDrives[index].Path)
}

func (catalog Catalog) SharedDrives() []settings.SharedDrive {
	return catalog.settings.SharedDrives
}
