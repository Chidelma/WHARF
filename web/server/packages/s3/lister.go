package s3

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"unicode/utf8"

	"wharf/browse"
)

type Lister struct {
	root  string
	query ListQuery
}

func (Lister) separator() string {
	return "/"
}

func NewLister(root string, query ListQuery) Lister {
	return Lister{root: root, query: query}
}

func (lister Lister) List() Listing {
	found := []FoundItem{}
	base, start := lister.split()
	lister.from(base, start, &found)
	return lister.listing(found)
}

func (lister Lister) split() (string, string) {
	index := strings.LastIndex(lister.query.Prefix, lister.separator())
	return lister.query.Prefix[:index+1], lister.query.Prefix[index+1:]
}

func (lister Lister) from(base string, start string, found *[]FoundItem) {
	folder, open := lister.baseFolder(base)
	if open {
		lister.visit(folder, base, start, found)
	}
}

func (lister Lister) baseFolder(base string) (string, bool) {
	hidden := slices.ContainsFunc(strings.Split(base, lister.separator()), browse.ItemNames{}.HiddenFromApps)
	path := strings.TrimRight(base, lister.separator())
	badPath := browse.RelativePath{}.Check(path)
	folder, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealFolder(lister.root, path)
	return folder, !hidden && badPath == nil && err == nil
}

func (lister Lister) visit(folder string, base string, start string, found *[]FoundItem) {
	for _, item := range lister.sorted(folder, start) {
		lister.take(item.Under(base), found)
	}
}

func (lister Lister) take(item FoundItem, found *[]FoundItem) {
	switch {
	case len(*found) > lister.query.Most:
	case item.Folder && !lister.query.Rolled():
		lister.descend(item, found)
	case item.Key > lister.query.After:
		*found = append(*found, item)
	}
}

func (lister Lister) descend(item FoundItem, found *[]FoundItem) {
	passed := lister.query.After >= item.Key && !strings.HasPrefix(lister.query.After, item.Key)
	if !passed {
		lister.visit(item.Path, item.Key, "", found)
	}
}

func (lister Lister) sorted(folder string, start string) []FoundItem {
	items := slices.DeleteFunc(lister.itemsIn(folder), func(item FoundItem) bool {
		return !lister.isWanted(item, start)
	})
	slices.SortFunc(items, FoundItem.Compare)
	return items
}

func (lister Lister) itemsIn(folder string) []FoundItem {
	entries, _ := os.ReadDir(folder)
	items := []FoundItem{}
	for _, entry := range entries {
		items = append(items, lister.itemOf(folder, entry))
	}
	return items
}

func (lister Lister) itemOf(folder string, entry os.DirEntry) FoundItem {
	return FoundItem{
		SortKey: lister.sortKey(entry),
		Folder:  entry.IsDir(),
		Path:    filepath.Join(folder, entry.Name()),
		Info:    entry,
	}
}

func (lister Lister) sortKey(entry os.DirEntry) string {
	if entry.IsDir() {
		return entry.Name() + lister.separator()
	}
	return entry.Name()
}

func (lister Lister) isWanted(item FoundItem, start string) bool {
	name := item.Info.Name()
	plain := utf8.ValidString(name) && !(browse.ItemNames{}).HiddenFromApps(name)
	kind := item.Folder || item.Info.Type().IsRegular()
	return plain && kind && strings.HasPrefix(item.SortKey, start)
}

func (lister Lister) listing(found []FoundItem) Listing {
	shown := found[:min(len(found), lister.query.Most)]
	entries := []Entry{}
	for _, item := range shown {
		entries = append(entries, lister.entry(item)...)
	}
	return Listing{Entries: entries, Truncated: len(found) > lister.query.Most}
}

func (lister Lister) entry(item FoundItem) []Entry {
	if item.Folder {
		return []Entry{{Folder: true, Key: item.Key}}
	}
	return lister.object(item)
}

func (lister Lister) object(item FoundItem) []Entry {
	info, err := item.Info.Info()
	if err != nil {
		return nil
	}
	etag := ETag{}.Of(NewNotes(lister.root), item.Path, info)
	return []Entry{{Key: item.Key, Size: info.Size(), Modified: info.ModTime(), ETag: etag}}
}
