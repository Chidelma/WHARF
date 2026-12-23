package places

import (
	"path/filepath"
	"strings"

	"wharf/accounts"
	"wharf/browse"
	"wharf/containers"
	"wharf/drives"
	"wharf/mirrors"
	"wharf/problem"
	"wharf/settings"
	"wharf/sharing"
)

type Writes struct {
	places Places
}

func (places Places) Writes() Writes {
	return Writes{places: places}
}

func (writes Writes) Noted(root string) {
	mirrors.NewPairBook(writes.places.folder).NoteChange(root)
}

func (writes Writes) Write(visitor Visitor, id string, path string) (containers.Spot, error) {
	err := browse.RelativePath{}.Check(path)
	if err != nil {
		return containers.Spot{}, problem.Messages{}.BadPath()
	}
	return writes.route(visitor, id, path)
}

func (writes Writes) Change(visitor Visitor, id string, path string) (containers.Spot, error) {
	spot, err := writes.Write(visitor, id, path)
	if err != nil {
		return spot, err
	}
	return spot, writes.notTop(spot)
}

func (writes Writes) Own(visitor Visitor, id string) (containers.Spot, error) {
	err := writes.notShared(id)
	if err != nil {
		return containers.Spot{}, err
	}
	return writes.Write(visitor, id, "")
}

func (writes Writes) IsVault(id string) bool {
	return strings.HasPrefix(id, writes.places.minePrefix())
}

func (writes Writes) Keeper() sharing.ShareKeeper {
	return sharing.NewShareKeeper(writes.places.folder, writes.places.catalog.PeopleDrives())
}

func (writes Writes) notTop(spot containers.Spot) error {
	if spot.IsTop() {
		return problem.Messages{}.LeftInPlace()
	}
	return nil
}

func (writes Writes) notShared(id string) error {
	if strings.HasPrefix(id, writes.places.sharedPrefix()) {
		return problem.Messages{}.TheirTrash()
	}
	return nil
}

func (writes Writes) route(visitor Visitor, id string, path string) (containers.Spot, error) {
	switch {
	case writes.places.Computer().Owns(id):
		return containers.Spot{}, writes.places.Computer().Refusal(visitor)
	case writes.IsVault(id):
		return writes.mine(visitor, strings.TrimPrefix(id, writes.places.minePrefix()), path)
	case strings.HasPrefix(id, writes.places.sharedPrefix()):
		return writes.shared(visitor, strings.TrimPrefix(id, writes.places.sharedPrefix()), path)
	}
	return writes.admin(visitor, id, path)
}

func (writes Writes) mine(visitor Visitor, key string, path string) (containers.Spot, error) {
	drive, err := writes.personDrive(visitor, key)
	if err != nil {
		return containers.Spot{}, err
	}
	root := accounts.VaultFolder{}.Path(drive.Path, visitor.Name)
	return containers.Spot{Root: root, Rest: path}, writes.places.openVault(drive.Path, visitor.Name)
}

func (writes Writes) shared(visitor Visitor, key string, path string) (containers.Spot, error) {
	drive, err := writes.personDrive(visitor, key)
	if err != nil {
		return containers.Spot{}, err
	}
	shared, err := writes.places.sharedItems()
	if err != nil {
		return containers.Spot{}, writes.places.unreadable(err)
	}
	spot, err := shared.WriteSpot(drive.Path, drives.DriveKey{}.Of(drive.Path), visitor.Name, path)
	if err != nil {
		return containers.Spot{}, err
	}
	return spot, containers.ShareLimit{}.Check(spot.Root, spot.Base, writes.nearestReal(spot.Full()))
}

func (writes Writes) admin(visitor Visitor, id string, path string) (containers.Spot, error) {
	if !visitor.IsAdmin() {
		return containers.Spot{}, problem.Messages{}.AdminOnly()
	}
	drive, err := writes.places.catalog.SharedDrive(id)
	if err != nil {
		return containers.Spot{}, err
	}
	err = writes.writable(drive)
	if err != nil {
		return containers.Spot{}, err
	}
	return Spots{places: writes.places}.unlessPrivate(drive.Path, path)
}

func (writes Writes) personDrive(visitor Visitor, key string) (settings.SharedDrive, error) {
	drive, err := writes.places.personDrive(visitor, key)
	if err != nil {
		return drive, err
	}
	return drive, writes.writable(drive)
}

func (Writes) writable(drive settings.SharedDrive) error {
	if !drive.Writable() {
		return problem.Messages{}.ReadOnly()
	}
	return nil
}

func (Writes) nearestReal(full string) string {
	for folder := full; ; folder = filepath.Dir(folder) {
		real, err := filepath.EvalSymlinks(folder)
		if err == nil {
			return real
		}
	}
}
