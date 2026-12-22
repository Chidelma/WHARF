package archives

import (
	"strings"

	"wharf/problem"
)

type ArchiveIndex struct {
	most    int
	entries map[string]TreeEntry
	folders map[string][]string
}

func NewArchiveIndex(most int) *ArchiveIndex {
	root := TreeEntry{Folder: true}
	return &ArchiveIndex{most: most, entries: map[string]TreeEntry{"": root}, folders: map[string][]string{}}
}

func (index *ArchiveIndex) Add(path string, entry TreeEntry) error {
	err := index.checkRoom()
	if err != nil {
		return err
	}
	clean, safe := InnerPath{}.Clean(path)
	index.addSafe(safe, clean, entry)
	return nil
}

func (index *ArchiveIndex) List(folder string) ([]TreeEntry, error) {
	err := index.checkFolder(folder)
	if err != nil {
		return nil, err
	}
	return index.children(folder), nil
}

func (index *ArchiveIndex) Find(path string) (TreeEntry, error) {
	return index.found(path)
}

func (index *ArchiveIndex) checkRoom() error {
	if len(index.entries) > index.most {
		return problem.Messages{}.TooManyItems()
	}
	return nil
}

func (index *ArchiveIndex) checkFolder(folder string) error {
	entry, err := index.Find(folder)
	if err != nil {
		return err
	}
	return index.mustBeFolder(entry)
}

func (index *ArchiveIndex) mustBeFolder(entry TreeEntry) error {
	if !entry.Folder {
		return problem.Messages{}.NotAFolder()
	}
	return nil
}

func (index *ArchiveIndex) found(path string) (TreeEntry, error) {
	entry, known := index.entries[path]
	if !known {
		return TreeEntry{}, problem.Messages{}.FolderMissing()
	}
	return entry, nil
}

func (index *ArchiveIndex) children(folder string) []TreeEntry {
	listed := []TreeEntry{}
	for _, path := range index.folders[folder] {
		listed = append(listed, index.entries[path])
	}
	return listed
}

func (index *ArchiveIndex) addSafe(safe bool, path string, entry TreeEntry) {
	if safe {
		index.addParents(path)
		index.place(path, entry)
	}
}

func (index *ArchiveIndex) addParents(path string) {
	parts := strings.Split(path, "/")
	for end := 1; end < len(parts); end++ {
		index.addFolderOnce(strings.Join(parts[:end], "/"))
	}
}

func (index *ArchiveIndex) addFolderOnce(path string) {
	if !index.entries[path].Folder {
		index.place(path, index.folderEntry(path))
	}
}

func (index *ArchiveIndex) place(path string, entry TreeEntry) {
	parent, name := InnerPath{}.ParentAndName(path)
	entry.Name = name
	_, known := index.entries[path]
	index.entries[path] = entry
	index.rememberChild(known, parent, path)
}

func (index *ArchiveIndex) rememberChild(known bool, parent string, path string) {
	if !known {
		index.folders[parent] = append(index.folders[parent], path)
	}
}

func (index *ArchiveIndex) folderEntry(path string) TreeEntry {
	_, name := InnerPath{}.ParentAndName(path)
	return TreeEntry{Name: name, Folder: true}
}
