package places

import (
	"strings"

	"wharf/accounts"
	"wharf/browse"
	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
	"wharf/volumes"
)

type Places struct {
	catalog drives.Catalog
	volumes volumes.VolumeList
}

func (Places) minePrefix() string {
	return "mine-"
}

func (Places) sharedPrefix() string {
	return "shared-"
}

func New(found settings.ServerSettings, list volumes.VolumeList) Places {
	catalog := drives.NewCatalog(found, drives.NewMountCheck(list.MountPaths()))
	return Places{catalog: catalog, volumes: list}
}

func FromEnvironment() (Places, error) {
	found, err := settings.FromEnvironment()
	return New(found, volumes.SystemVolumes()), err
}

func (places Places) Drives(visitor Visitor) []drives.DriveView {
	found := places.volumes.Read()
	return append(places.homes(visitor, found), places.adminDrives(visitor, found)...)
}

func (places Places) homes(visitor Visitor, found []volumes.Volume) []drives.DriveView {
	if !visitor.Named() {
		return []drives.DriveView{}
	}
	return drives.NewHomePlaces(places.catalog, found).Views(!visitor.IsAdmin())
}

func (places Places) adminDrives(visitor Visitor, found []volumes.Volume) []drives.DriveView {
	if !visitor.IsAdmin() {
		return []drives.DriveView{}
	}
	return places.catalog.AdminViews(found)
}

func (places Places) Items(visitor Visitor, id string, path string) (browse.FolderView, error) {
	if err := (browse.RelativePath{}).Check(path); err != nil {
		return browse.FolderView{}, err
	}
	return places.itemsOf(visitor, id, path)
}

func (places Places) itemsOf(visitor Visitor, id string, path string) (browse.FolderView, error) {
	switch {
	case strings.HasPrefix(id, places.minePrefix()):
		return places.mine(visitor, strings.TrimPrefix(id, places.minePrefix()), path)
	case strings.HasPrefix(id, places.sharedPrefix()):
		return places.shared(visitor, strings.TrimPrefix(id, places.sharedPrefix()), path)
	default:
		return places.adminItems(visitor, id, path)
	}
}

func (places Places) adminItems(visitor Visitor, id string, path string) (browse.FolderView, error) {
	if !visitor.IsAdmin() {
		return browse.FolderView{}, problem.Messages{}.AdminOnly()
	}
	return places.driveItems(id, path)
}

func (places Places) driveItems(id string, path string) (browse.FolderView, error) {
	drive, err := places.catalog.SharedDrive(id)
	if err != nil {
		return browse.FolderView{}, err
	}
	return places.unlessPrivate(drive, path, browse.NewPrivateFolders(places.catalog.VaultFolders()))
}

func (places Places) unlessPrivate(drive settings.SharedDrive, path string, private browse.PrivateFolders) (browse.FolderView, error) {
	if private.Covers(drive.Path, path) {
		return browse.FolderView{}, problem.Messages{}.FolderMissing()
	}
	return places.read(drive, drive.Path, path, private)
}

func (places Places) mine(visitor Visitor, key string, path string) (browse.FolderView, error) {
	drive, err := places.personDrive(visitor, key)
	if err != nil {
		return browse.FolderView{}, err
	}
	if err := places.openVault(drive.Path, visitor.Name); err != nil {
		return browse.FolderView{}, err
	}
	root := accounts.VaultFolder{}.Path(drive.Path, visitor.Name)
	return places.read(drive, root, path, browse.NewPrivateFolders(nil))
}

func (places Places) openVault(drive string, name string) error {
	return places.madeVault(accounts.VaultFolder{}.Open(drive, name))
}

func (Places) madeVault(err error) error {
	if err != nil {
		return problem.Messages{}.VaultNotMade(err)
	}
	return nil
}

func (places Places) shared(visitor Visitor, key string, path string) (browse.FolderView, error) {
	if _, err := places.personDrive(visitor, key); err != nil {
		return browse.FolderView{}, err
	}
	return places.sharedList(path)
}

func (Places) sharedList(path string) (browse.FolderView, error) {
	if path != "" {
		return browse.FolderView{}, problem.Messages{}.FolderMissing()
	}
	return browse.FolderView{Items: []browse.ItemView{}, ReadOnly: true}, nil
}

func (places Places) personDrive(visitor Visitor, key string) (settings.SharedDrive, error) {
	if !visitor.Named() {
		return settings.SharedDrive{}, problem.Messages{}.SignInFirst()
	}
	return places.catalog.PeopleDrive(key)
}

func (Places) read(drive settings.SharedDrive, root string, path string, private browse.PrivateFolders) (browse.FolderView, error) {
	view, err := browse.NewFolderReader(private).Read(root, path)
	view.ReadOnly = !drive.Writable()
	return view, err
}
