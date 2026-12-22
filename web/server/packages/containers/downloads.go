package containers

import (
	"net/http"

	"wharf/archives"
	"wharf/browse"
	"wharf/problem"
	"wharf/zips"
)

type Downloads struct{}

func (downloads Downloads) Zip(spot Spot, private browse.PrivateFolders, asked string) (*http.Response, error) {
	if err := (OwnNames{}).Check(spot.Path()); err != nil {
		return nil, err
	}
	place, found, err := PlaceFinder{}.Find(spot.Root, spot.Path())
	if err != nil {
		return nil, err
	}
	return downloads.choose(spot, private, asked, place, found)
}

func (downloads Downloads) Item(spot Spot, name string, private browse.PrivateFolders) (zips.ZipItem, error) {
	if err := downloads.refuseArchive(spot); err != nil {
		return zips.ZipItem{}, err
	}
	real, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealItem(spot.Root, spot.Path())
	if err != nil {
		return zips.ZipItem{}, err
	}
	return zips.ZipItem{Path: real, Name: name, Private: private}, ShareLimit{}.Check(spot.Root, spot.Base, real)
}

func (downloads Downloads) refuseArchive(spot Spot) error {
	place, found, err := PlaceFinder{}.Find(spot.Root, spot.Path())
	if err != nil {
		return err
	}
	return downloads.oneAtATime(found && place.Inner != "")
}

func (Downloads) oneAtATime(inside bool) error {
	if inside {
		return problem.Messages{}.OneAtATime()
	}
	return nil
}

func (downloads Downloads) choose(spot Spot, private browse.PrivateFolders, asked string, place ArchivePlace, found bool) (*http.Response, error) {
	if found {
		return downloads.archive(spot, asked, place)
	}
	return downloads.folder(spot, private, asked)
}

func (downloads Downloads) archive(spot Spot, asked string, place ArchivePlace) (*http.Response, error) {
	if err := (ShareLimit{}).Check(spot.Root, spot.Base, place.File); err != nil {
		return nil, err
	}
	members, err := archives.ArchiveLibrary{}.Members(place.File, place.Inner)
	if err != nil {
		return nil, err
	}
	return zips.ZipAnswer{}.Of(asked, func(entries zips.ZipEntry) error {
		return zips.NewArchiveZip(entries).Write(place.File, members)
	}), nil
}

func (Downloads) folder(spot Spot, private browse.PrivateFolders, asked string) (*http.Response, error) {
	real, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealFolder(spot.Root, spot.Path())
	if err != nil {
		return nil, err
	}
	if err := (ShareLimit{}).Check(spot.Root, spot.Base, real); err != nil {
		return nil, err
	}
	return zips.ZipAnswer{}.Of(asked, func(entries zips.ZipEntry) error {
		return zips.NewDriveZip(entries).Folder(real, private)
	}), nil
}
