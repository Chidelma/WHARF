package places

import (
	"net/http"
	"strings"

	"wharf/accounts"
	"wharf/browse"
	"wharf/containers"
	"wharf/drives"
	"wharf/preview"
	"wharf/problem"
)

type Spots struct {
	places Places
}

func (spots Spots) Text(visitor Visitor, id string, path string) (preview.TextView, error) {
	err := spots.bucketAllowed(visitor, id, path)
	if err != nil {
		return preview.TextView{}, err
	}
	return spots.textOf(visitor, id, path)
}

func (spots Spots) File(visitor Visitor, id string, path string, wanted preview.WantedFile) (*http.Response, error) {
	err := spots.bucketAllowed(visitor, id, path)
	if err != nil {
		return nil, err
	}
	return spots.fileOf(visitor, id, path, wanted)
}

func (spots Spots) bucketAllowed(visitor Visitor, id string, path string) error {
	if !spots.places.buckets.Owns(id) {
		return nil
	}
	err := browse.RelativePath{}.Check(path)
	if err != nil {
		return err
	}
	return spots.onlyAdmin(visitor)
}

func (Spots) onlyAdmin(visitor Visitor) error {
	if !visitor.IsAdmin() {
		return problem.Messages{}.AdminOnly()
	}
	return nil
}

func (spots Spots) textOf(visitor Visitor, id string, path string) (preview.TextView, error) {
	if spots.places.buckets.Owns(id) {
		return spots.places.buckets.Text(id, path)
	}
	spot, err := spots.Find(visitor, id, path)
	if err != nil {
		return preview.TextView{}, err
	}
	return containers.Files{}.Text(spot)
}

func (spots Spots) fileOf(visitor Visitor, id string, path string, wanted preview.WantedFile) (*http.Response, error) {
	if spots.places.buckets.Owns(id) {
		return spots.places.buckets.File(id, path, wanted)
	}
	spot, err := spots.Find(visitor, id, path)
	if err != nil {
		return nil, err
	}
	return containers.Files{}.Answer(spot, wanted)
}

func (spots Spots) Find(visitor Visitor, id string, path string) (containers.Spot, error) {
	if err := (browse.RelativePath{}).Check(path); err != nil {
		return containers.Spot{}, err
	}
	return spots.route(visitor, id, path)
}

func (spots Spots) route(visitor Visitor, id string, path string) (containers.Spot, error) {
	switch {
	case spots.places.Computer().Owns(id):
		return spots.places.Computer().Spot(visitor, id, path)
	case strings.HasPrefix(id, spots.places.minePrefix()):
		return spots.mine(visitor, strings.TrimPrefix(id, spots.places.minePrefix()), path)
	case strings.HasPrefix(id, spots.places.sharedPrefix()):
		return spots.shared(visitor, strings.TrimPrefix(id, spots.places.sharedPrefix()), path)
	default:
		return spots.admin(visitor, id, path)
	}
}

func (spots Spots) mine(visitor Visitor, key string, path string) (containers.Spot, error) {
	drive, err := spots.places.personDrive(visitor, key)
	if err != nil {
		return containers.Spot{}, err
	}
	root := accounts.VaultFolder{}.Path(drive.Path, visitor.Name)
	return containers.Spot{Root: root, Rest: path}, spots.places.openVault(drive.Path, visitor.Name)
}

func (spots Spots) shared(visitor Visitor, key string, path string) (containers.Spot, error) {
	drive, err := spots.places.personDrive(visitor, key)
	if err != nil {
		return containers.Spot{}, err
	}
	shared, err := spots.places.sharedItems()
	if err != nil {
		return containers.Spot{}, spots.places.unreadable(err)
	}
	return shared.Spot(drive.Path, drives.DriveKey{}.Of(drive.Path), visitor.Name, path)
}

func (spots Spots) admin(visitor Visitor, id string, path string) (containers.Spot, error) {
	if !visitor.IsAdmin() {
		return containers.Spot{}, problem.Messages{}.AdminOnly()
	}
	drive, err := spots.places.catalog.SharedDrive(id)
	if err != nil {
		return containers.Spot{}, err
	}
	return spots.unlessPrivate(drive.Path, path)
}

func (spots Spots) unlessPrivate(root string, path string) (containers.Spot, error) {
	if browse.NewPrivateFolders(spots.places.catalog.VaultFolders()).Covers(root, path) {
		return containers.Spot{}, problem.Messages{}.FolderMissing()
	}
	return containers.Spot{Root: root, Rest: path}, nil
}
