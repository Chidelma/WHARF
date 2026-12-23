package places

import (
	"errors"
	"slices"
	"strings"

	"wharf/accounts"
	"wharf/browse"
	"wharf/buckets"
	"wharf/containers"
	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
	"wharf/sharing"
	"wharf/volumes"
)

type Places struct {
	catalog  drives.Catalog
	computer drives.ComputerDrives
	volumes  volumes.VolumeList
	folder   string
	file     string
	buckets  buckets.BucketFiles
}

func (Places) minePrefix() string {
	return "mine-"
}

func (Places) sharedPrefix() string {
	return "shared-"
}

func New(found settings.ServerSettings, list volumes.VolumeList) Places {
	catalog := drives.NewCatalog(found, drives.NewMountCheck(list.MountPaths()))
	board := buckets.NewBucketBoard(found, buckets.UsualAwsFiles(), buckets.Endpoint{}.Ports())
	computer := drives.NewComputerDrives(volumes.SystemComputerVolumes())
	return Places{buckets: buckets.NewBucketFiles(board), catalog: catalog, computer: computer, volumes: list, folder: found.Folder, file: found.File}
}

func (places Places) WithComputer(found volumes.ComputerVolumes) Places {
	places.computer = drives.NewComputerDrives(found)
	return places
}

func FromEnvironment() (Places, error) {
	found, err := settings.FromEnvironment()
	return New(found, volumes.SystemVolumes()), err
}

func (places Places) Drives(visitor Visitor) []drives.DriveView {
	found := places.volumes.Read()
	return slices.Concat(places.homes(visitor, found), places.adminDrives(visitor, found), places.computerDrives(visitor))
}

func (places Places) homes(visitor Visitor, found []volumes.Volume) []drives.DriveView {
	if !visitor.Named() {
		return []drives.DriveView{}
	}
	return drives.NewHomePlaces(places.catalog, found).Views(!visitor.IsAdmin())
}

func (places Places) computerDrives(visitor Visitor) []drives.DriveView {
	if !visitor.IsMachine() {
		return []drives.DriveView{}
	}
	return places.computer.Views()
}

func (places Places) adminDrives(visitor Visitor, found []volumes.Volume) []drives.DriveView {
	if !visitor.IsAdmin() {
		return []drives.DriveView{}
	}
	return places.catalog.AdminViews(found)
}

func (places Places) Spots() Spots {
	return Spots{places: places}
}

func (places Places) Items(visitor Visitor, id string, path string) (browse.FolderView, error) {
	if err := (browse.RelativePath{}).Check(path); err != nil {
		return browse.FolderView{}, err
	}
	return places.itemsOf(visitor, id, path)
}

func (places Places) itemsOf(visitor Visitor, id string, path string) (browse.FolderView, error) {
	switch {
	case places.Computer().Owns(id):
		return places.Computer().Items(visitor, id, path)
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
	return places.bucketOrDrive(id, path)
}

func (places Places) bucketOrDrive(id string, path string) (browse.FolderView, error) {
	if places.buckets.Owns(id) {
		return places.buckets.Items(id, path)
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
	view, err := places.read(drive, root, path, browse.NewPrivateFolders(nil))
	if err != nil {
		return view, err
	}
	return places.withMarks(view, drive, visitor.Name, path)
}

func (places Places) withMarks(view browse.FolderView, drive settings.SharedDrive, name string, path string) (browse.FolderView, error) {
	marks, err := places.marks(drive, name, path)
	view.Shares = marks
	return view, places.unreadable(err)
}

func (Places) unreadable(err error) error {
	if err != nil {
		return problem.Messages{}.Unreadable(err.Error())
	}
	return nil
}

func (places Places) marks(drive settings.SharedDrive, name string, path string) (map[string]browse.ShareMark, error) {
	if !drive.Writable() {
		return nil, nil
	}
	shared, err := places.sharedItems()
	return shared.Marks(drives.DriveKey{}.Of(drive.Path), name, path), err
}

func (places Places) sharedItems() (sharing.SharedItems, error) {
	shares, err := sharing.ShareBook{}.Load(places.folder)
	people, otherErr := accounts.NewAccountStore(places.folder).Book()
	return sharing.NewSharedItems(shares, people), errors.Join(err, otherErr)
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
	drive, err := places.personDrive(visitor, key)
	if err != nil {
		return browse.FolderView{}, err
	}
	shared, err := places.sharedItems()
	if err != nil {
		return browse.FolderView{}, places.unreadable(err)
	}
	return places.sharedView(shared, drive, visitor.Name, path)
}

func (places Places) sharedView(shared sharing.SharedItems, drive settings.SharedDrive, name string, path string) (browse.FolderView, error) {
	key := drives.DriveKey{}.Of(drive.Path)
	if path == "" {
		return shared.List(drive.Path, key, name), nil
	}
	view, err := shared.Folder(drive.Path, key, name, path)
	return places.limitedByDrive(view, drive), err
}

func (Places) limitedByDrive(view browse.FolderView, drive settings.SharedDrive) browse.FolderView {
	view.ReadOnly = view.ReadOnly || !drive.Writable()
	return view
}

func (places Places) personDrive(visitor Visitor, key string) (settings.SharedDrive, error) {
	if !visitor.Named() {
		return settings.SharedDrive{}, problem.Messages{}.SignInFirst()
	}
	return places.catalog.PeopleDrive(key)
}

func (places Places) read(drive settings.SharedDrive, root string, path string, private browse.PrivateFolders) (browse.FolderView, error) {
	view, err := containers.NewFolders(private).Read(root, path)
	return places.limitedByDrive(view, drive), err
}
