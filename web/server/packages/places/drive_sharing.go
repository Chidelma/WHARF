package places

import (
	"slices"

	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
)

type DriveSharing struct {
	places Places
}

func (places Places) DriveSharing() DriveSharing {
	return DriveSharing{places: places}
}

func (DriveSharing) accesses() []string {
	return []string{"read-only", "read-write"}
}

func (sharing DriveSharing) Share(visitor Visitor, id string, access string) error {
	err := sharing.adminWith(visitor, access)
	if err != nil {
		return err
	}
	path, err := sharing.volume(id)
	if err != nil {
		return err
	}
	return sharing.file().Share(settings.SharedDrive{Path: path, Access: access})
}

func (sharing DriveSharing) Stop(visitor Visitor, id string) error {
	err := sharing.admin(visitor)
	if err != nil {
		return err
	}
	shared := sharing.places.catalog.SharedDrives()
	err = sharing.unmirrored(drives.LoadMirrorPairs(sharing.places.folder).Use(id, shared))
	if err != nil {
		return err
	}
	drive, err := sharing.shared(id, shared)
	if err != nil {
		return err
	}
	return sharing.file().StopSharing(drive.Path)
}

func (sharing DriveSharing) adminWith(visitor Visitor, access string) error {
	if !slices.Contains(sharing.accesses(), access) {
		return problem.Messages{}.BadAccess()
	}
	return sharing.admin(visitor)
}

func (DriveSharing) admin(visitor Visitor) error {
	if !visitor.IsAdmin() {
		return problem.Messages{}.AdminOnly()
	}
	return nil
}

func (DriveSharing) unmirrored(used bool) error {
	if used {
		return problem.Messages{}.MirrorUsesDrive()
	}
	return nil
}

func (sharing DriveSharing) volume(id string) (string, error) {
	paths := sharing.places.volumes.MountPaths()
	index := slices.IndexFunc(paths, func(path string) bool {
		return drives.DriveKey{}.Of(path) == id
	})
	if index < 0 {
		return "", problem.Messages{}.NoSuchDrive()
	}
	return paths[index], nil
}

func (DriveSharing) shared(id string, shared []settings.SharedDrive) (settings.SharedDrive, error) {
	index := slices.IndexFunc(shared, func(drive settings.SharedDrive) bool {
		return drives.DriveKey{}.Of(drive.Path) == id
	})
	if index < 0 {
		return settings.SharedDrive{}, problem.Messages{}.NotShared()
	}
	return shared[index], nil
}

func (sharing DriveSharing) file() settings.SettingsFile {
	return settings.NewSettingsFile(sharing.places.file)
}
