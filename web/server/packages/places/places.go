package places

import (
	"slices"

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

func (Places) adminRole() string {
	return "Admin"
}

func New(found settings.ServerSettings, list volumes.VolumeList) Places {
	catalog := drives.NewCatalog(found, drives.NewMountCheck(list.MountPaths()))
	return Places{catalog: catalog, volumes: list}
}

func FromEnvironment() (Places, error) {
	found, err := settings.FromEnvironment()
	return New(found, volumes.SystemVolumes()), err
}

func (places Places) Drives(roles []string) []drives.DriveView {
	if !places.isAdmin(roles) {
		return []drives.DriveView{}
	}
	return places.catalog.AdminViews(places.volumes.Read())
}

func (places Places) Items(roles []string, id string, path string) (browse.FolderView, error) {
	if err := (browse.RelativePath{}).Check(path); err != nil {
		return browse.FolderView{}, err
	}
	if !places.isAdmin(roles) {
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
	return places.read(drive, path, private)
}

func (Places) read(drive settings.SharedDrive, path string, private browse.PrivateFolders) (browse.FolderView, error) {
	view, err := browse.NewFolderReader(private).Read(drive.Path, path)
	view.ReadOnly = !drive.Writable()
	return view, err
}

func (places Places) isAdmin(roles []string) bool {
	return slices.Contains(roles, places.adminRole())
}
