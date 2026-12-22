package containers

import (
	"path"
	"path/filepath"

	"wharf/browse"
	"wharf/problem"
)

type Folders struct {
	private browse.PrivateFolders
}

func NewFolders(private browse.PrivateFolders) Folders {
	return Folders{private: private}
}

func (folders Folders) Read(root string, inside string) (browse.FolderView, error) {
	return folders.ReadBelow(root, "", inside)
}

func (folders Folders) ReadBelow(root string, base string, rest string) (browse.FolderView, error) {
	place, found, err := PlaceFinder{}.Find(root, path.Join(base, rest))
	if err != nil {
		return browse.FolderView{}, err
	}
	return folders.readFound(place, found, root, base, rest)
}

func (folders Folders) readFound(place ArchivePlace, found bool, root string, base string, rest string) (browse.FolderView, error) {
	if !found {
		return browse.NewFolderReader(folders.private).Read(filepath.Join(root, base), rest)
	}
	return folders.archive(place, root, base, path.Join(base, rest))
}

func (folders Folders) archive(place ArchivePlace, root string, base string, shown string) (browse.FolderView, error) {
	limit, err := browse.NewFolderReader(folders.private).RealItem(root, base)
	if err != nil {
		return browse.FolderView{}, err
	}
	return folders.inside(limit, place, shown)
}

func (Folders) inside(limit string, place ArchivePlace, shown string) (browse.FolderView, error) {
	if !(browse.PathRule{}).Inside(limit, place.File) {
		return browse.FolderView{}, problem.Messages{}.Outside()
	}
	return ArchiveReader{}.View(place, shown)
}
