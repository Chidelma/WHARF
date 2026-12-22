package s3

import (
	"io/fs"
	"strings"
)

type FoundItem struct {
	SortKey string
	Key     string
	Folder  bool
	Path    string
	Info    fs.DirEntry
}

func (item FoundItem) Under(base string) FoundItem {
	item.Key = base + item.SortKey
	return item
}

func (item FoundItem) Compare(other FoundItem) int {
	return strings.Compare(item.SortKey, other.SortKey)
}
