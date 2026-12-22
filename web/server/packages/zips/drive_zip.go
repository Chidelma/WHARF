package zips

import (
	"io"
	"os"
	"path/filepath"

	"wharf/browse"
	"wharf/problem"
)

type DriveZip struct {
	entries ZipEntry
}

func NewDriveZip(entries ZipEntry) DriveZip {
	return DriveZip{entries: entries}
}

func (made DriveZip) Folder(folder string, private browse.PrivateFolders) error {
	return made.children(ZipItem{Path: folder, Private: private})
}

func (made DriveZip) Items(items []ZipItem) error {
	for _, item := range items {
		if err := made.add(item); err != nil {
			return err
		}
	}
	return nil
}

func (made DriveZip) children(folder ZipItem) error {
	found, err := os.ReadDir(folder.Path)
	if err != nil {
		return made.unreadable(err)
	}
	return made.Items(made.itemsOf(folder, found))
}

func (DriveZip) itemsOf(folder ZipItem, found []os.DirEntry) []ZipItem {
	items := []ZipItem{}
	for _, entry := range found {
		items = append(items, ZipItem{
			Path:    filepath.Join(folder.Path, entry.Name()),
			Name:    folder.Name + entry.Name(),
			Private: folder.Private,
		})
	}
	return items
}

func (made DriveZip) add(item ZipItem) error {
	if made.leftOut(item) {
		return nil
	}
	return made.addFound(item)
}

func (DriveZip) leftOut(item ZipItem) bool {
	return browse.ItemNames{}.IsWharfs(filepath.Base(item.Name)) || item.Private.Hides(item.Path)
}

func (made DriveZip) addFound(item ZipItem) error {
	info, err := os.Lstat(item.Path)
	if err != nil {
		return made.unreadable(err)
	}
	return made.addInfo(item, info)
}

func (made DriveZip) addInfo(item ZipItem, info os.FileInfo) error {
	switch {
	case info.IsDir():
		return made.addFolder(item, info)
	case info.Mode().IsRegular():
		return made.addFile(item, info)
	}
	return nil
}

func (made DriveZip) addFolder(item ZipItem, info os.FileInfo) error {
	if err := made.entries.Folder(item.Name, info.ModTime()); err != nil {
		return err
	}
	item.Name += "/"
	return made.children(item)
}

func (made DriveZip) addFile(item ZipItem, info os.FileInfo) error {
	out, err := made.entries.File(item.Name, info.ModTime())
	if err != nil {
		return err
	}
	return made.copy(out, item.Path)
}

func (made DriveZip) copy(out io.Writer, path string) error {
	file, err := os.Open(path)
	if err != nil {
		return made.unreadable(err)
	}
	defer file.Close()
	_, err = io.Copy(out, file)
	return err
}

func (DriveZip) unreadable(err error) error {
	return problem.Messages{}.Unreadable(problem.OsError{}.Text(err))
}
