package containers

import (
	"wharf/archives"
	"wharf/browse"
)

type ArchiveReader struct{}

func (ArchiveReader) folderKind() string {
	return "folder"
}

func (ArchiveReader) fileKind() string {
	return "file"
}

func (reader ArchiveReader) View(place ArchivePlace, path string) (browse.FolderView, error) {
	entries, err := archives.ArchiveLibrary{}.List(place.File, place.Inner)
	if err != nil {
		return browse.FolderView{}, err
	}
	view := browse.NewFolderReader(browse.NewPrivateFolders(nil)).View(path, reader.items(entries))
	view.ReadOnly = true
	view.Archive = true
	return view, nil
}

func (reader ArchiveReader) items(entries []archives.TreeEntry) []browse.ItemView {
	items := []browse.ItemView{}
	for _, entry := range entries {
		items = append(items, reader.itemOf(entry))
	}
	return items
}

func (reader ArchiveReader) itemOf(entry archives.TreeEntry) browse.ItemView {
	return browse.ItemView{
		Name:            entry.Name,
		Kind:            reader.kindOf(entry.Folder),
		SizeBytes:       entry.SizeBytes,
		ModifiedSeconds: entry.ModifiedSeconds,
		Hidden:          browse.ItemNames{}.Hidden(entry.Name),
	}
}

func (reader ArchiveReader) kindOf(folder bool) string {
	if folder {
		return reader.folderKind()
	}
	return reader.fileKind()
}
