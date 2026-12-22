package archives

import (
	"strings"

	"wharf/problem"
)

type ArchiveIndex struct {
	most      int
	entries   map[string]TreeEntry
	folders   map[string][]string
	positions map[string]int
}

func NewArchiveIndex(most int) *ArchiveIndex {
	root := TreeEntry{Folder: true}
	return &ArchiveIndex{most: most, entries: map[string]TreeEntry{"": root}, folders: map[string][]string{}, positions: map[string]int{}}
}

func (index *ArchiveIndex) Add(path string, entry TreeEntry, position int) error {
	err := index.checkRoom()
	if err != nil {
		return err
	}
	clean, safe := InnerPath{}.Clean(path)
	index.addSafe(safe, clean, entry, position)
	return nil
}

func (index *ArchiveIndex) FileAt(path string) (TreeEntry, int, error) {
	entry, err := index.Find(path)
	if err != nil {
		return TreeEntry{}, 0, err
	}
	return entry, index.positions[path], index.mustBeFile(entry)
}

func (index *ArchiveIndex) mustBeFile(entry TreeEntry) error {
	if entry.Folder {
		return problem.Messages{}.NotAFile()
	}
	return nil
}

func (index *ArchiveIndex) List(folder string) ([]TreeEntry, error) {
	err := index.checkFolder(folder)
	if err != nil {
		return nil, err
	}
	return index.children(folder), nil
}

func (index *ArchiveIndex) File(path string) (ArchiveMember, error) {
	entry, position, err := index.FileAt(path)
	return ArchiveMember{Path: entry.Name, Inner: path, Entry: entry, Position: position}, err
}

func (index *ArchiveIndex) Members(folder string) ([]ArchiveMember, error) {
	err := index.checkFolder(folder)
	if err != nil {
		return nil, err
	}
	return index.below(folder, ""), nil
}

func (index *ArchiveIndex) below(folder string, prefix string) []ArchiveMember {
	members := []ArchiveMember{}
	for _, path := range index.folders[folder] {
		entry := index.entries[path]
		member := ArchiveMember{Path: prefix + entry.Name, Inner: path, Entry: entry, Position: index.positions[path]}
		members = append(append(members, member), index.below(path, member.Path+"/")...)
	}
	return members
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

func (index *ArchiveIndex) addSafe(safe bool, path string, entry TreeEntry, position int) {
	if safe {
		index.addParents(path)
		index.place(path, entry)
		index.positions[path] = position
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
