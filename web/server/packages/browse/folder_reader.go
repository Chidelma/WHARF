package browse

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"wharf/problem"
)

type FolderReader struct {
	private PrivateFolders
}

func NewFolderReader(private PrivateFolders) FolderReader {
	return FolderReader{private: private}
}

func (FolderReader) limit() int {
	return 50000
}

func (FolderReader) folderKind() string {
	return "folder"
}

func (FolderReader) fileKind() string {
	return "file"
}

func (reader FolderReader) Read(root string, path string) (FolderView, error) {
	folder, err := reader.RealFolder(root, path)
	if err != nil {
		return FolderView{}, err
	}
	entries, err := os.ReadDir(folder)
	if err != nil {
		return FolderView{}, problem.Messages{}.Unreadable(reader.reason(err))
	}
	return reader.viewOf(path, reader.sorted(reader.items(folder, entries))), nil
}

func (reader FolderReader) RealFolder(root string, path string) (string, error) {
	folder, err := reader.RealItem(root, path)
	if err != nil {
		return "", err
	}
	return folder, reader.checkIsFolder(folder)
}

func (reader FolderReader) RealItem(root string, path string) (string, error) {
	realRoot, err := reader.resolved(root)
	if err != nil {
		return "", err
	}
	item, err := reader.resolved(filepath.Join(root, path))
	if err != nil {
		return "", err
	}
	return item, reader.checkInside(realRoot, item)
}

func (reader FolderReader) resolved(path string) (string, error) {
	real, err := filepath.EvalSymlinks(path)
	if errors.Is(err, fs.ErrNotExist) {
		return "", problem.Messages{}.FolderMissing()
	}
	if err != nil {
		return "", problem.Messages{}.Unreadable(reader.reason(err))
	}
	return real, nil
}

func (reader FolderReader) checkInside(realRoot string, item string) error {
	if !(PathRule{}).Inside(realRoot, item) {
		return problem.Messages{}.Outside()
	}
	return nil
}

func (reader FolderReader) checkIsFolder(folder string) error {
	info, err := os.Stat(folder)
	if err != nil || !info.IsDir() {
		return problem.Messages{}.NotAFolder()
	}
	return nil
}

func (FolderReader) reason(err error) string {
	if errors.Is(err, fs.ErrPermission) {
		return "permission denied"
	}
	return "other error"
}

func (reader FolderReader) items(folder string, entries []os.DirEntry) []ItemView {
	items := make([]ItemView, 0, len(entries))
	for _, entry := range entries {
		items = append(items, reader.itemOf(folder, entry.Name())...)
	}
	return items
}

func (reader FolderReader) itemOf(folder string, name string) []ItemView {
	full := filepath.Join(folder, name)
	if (ItemNames{}).IsWharfs(name) || reader.private.Hides(full) {
		return []ItemView{}
	}
	return reader.statItem(full, name)
}

func (reader FolderReader) Item(name string, full string) []ItemView {
	return reader.statItem(full, name)
}

func (reader FolderReader) statItem(full string, name string) []ItemView {
	info, err := os.Stat(full)
	if err != nil {
		return []ItemView{}
	}
	return reader.viewOfInfo(name, info)
}

func (reader FolderReader) viewOfInfo(name string, info fs.FileInfo) []ItemView {
	kind := reader.kindOf(info)
	if kind == "" {
		return []ItemView{}
	}
	return []ItemView{reader.itemView(name, kind, info)}
}

func (reader FolderReader) kindOf(info fs.FileInfo) string {
	switch {
	case info.IsDir():
		return reader.folderKind()
	case info.Mode().IsRegular():
		return reader.fileKind()
	default:
		return ""
	}
}

func (reader FolderReader) itemView(name string, kind string, info fs.FileInfo) ItemView {
	modified := info.ModTime().Unix()
	names := ItemNames{}
	return ItemView{
		Name: name, Kind: kind, SizeBytes: uint64(info.Size()), ModifiedSeconds: &modified,
		Hidden: names.Hidden(name), Opens: kind == reader.fileKind() && names.Opens(name),
	}
}

func (reader FolderReader) ViewOfEntry(name string, info fs.FileInfo) []ItemView {
	return reader.viewOfInfo(name, info)
}

func (reader FolderReader) View(path string, items []ItemView) FolderView {
	return reader.viewOf(path, reader.sorted(items))
}

func (reader FolderReader) Sorted(items []ItemView) []ItemView {
	return reader.sorted(items)
}

func (reader FolderReader) sorted(items []ItemView) []ItemView {
	slices.SortStableFunc(items, reader.compare)
	return items
}

func (reader FolderReader) compare(first ItemView, second ItemView) int {
	return strings.Compare(reader.sortKey(first), reader.sortKey(second))
}

func (reader FolderReader) sortKey(item ItemView) string {
	if item.Kind == reader.folderKind() {
		return "0" + strings.ToLower(item.Name)
	}
	return "1" + strings.ToLower(item.Name)
}

func (reader FolderReader) viewOf(path string, items []ItemView) FolderView {
	truncated := len(items) > reader.limit()
	return FolderView{Path: path, Items: items[:min(len(items), reader.limit())], Truncated: truncated}
}
