package containers

import (
	"net/http"
	"os"
	"path"

	"wharf/archives"
	"wharf/browse"
	"wharf/preview"
	"wharf/problem"
)

type Files struct{}

func (files Files) Locate(spot Spot) (Location, error) {
	full := path.Join(spot.Base, spot.Rest)
	place, found, err := PlaceFinder{}.Find(spot.Root, full)
	if err != nil {
		return Location{}, err
	}
	return files.choose(spot.Root, spot.Base, full, place, found && place.Inner != "")
}

func (files Files) Text(spot Spot) (preview.TextView, error) {
	location, err := files.Locate(spot)
	if err != nil {
		return preview.TextView{}, err
	}
	return files.textOf(location)
}

func (files Files) Answer(spot Spot, wanted preview.WantedFile) (*http.Response, error) {
	location, err := files.Locate(spot)
	if err != nil {
		return nil, err
	}
	return files.answerOf(location, wanted)
}

func (files Files) choose(root string, base string, full string, place ArchivePlace, inside bool) (Location, error) {
	if inside {
		return Location{Place: place, InArchive: true}, ShareLimit{}.Check(root, base, place.File)
	}
	return files.plainLocation(root, base, full)
}

func (files Files) plainLocation(root string, base string, full string) (Location, error) {
	err := OwnNames{}.Check(full)
	if err != nil {
		return Location{}, err
	}
	real, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealItem(root, full)
	if err != nil {
		return Location{}, err
	}
	err = files.checkFile(real)
	if err != nil {
		return Location{}, err
	}
	return Location{Real: real}, ShareLimit{}.Check(root, base, real)
}

func (Files) checkFile(real string) error {
	info, err := os.Stat(real)
	if err != nil || !info.Mode().IsRegular() {
		return problem.Messages{}.NotAFile()
	}
	return nil
}

func (Files) textOf(location Location) (preview.TextView, error) {
	if !location.InArchive {
		return preview.TextReader{}.Read(location.Real)
	}
	data, size, err := archives.ArchiveLibrary{}.Read(location.Place.File, location.Place.Inner, preview.TextReader{}.Limit())
	return preview.TextReader{}.FromBytes(data, size), err
}

func (Files) answerOf(location Location, wanted preview.WantedFile) (*http.Response, error) {
	if location.InArchive {
		return ArchiveFile{}.Answer(location.Place, wanted)
	}
	return preview.FileAnswer{}.Of(location.Real, wanted)
}
