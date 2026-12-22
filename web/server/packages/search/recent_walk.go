package search

import (
	"cmp"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"time"

	"wharf/browse"
	"wharf/changes"
)

type RecentWalk struct {
	limits  Limits
	files   []RecentFile
	stack   []StartFolder
	scanned uint64
	started time.Time
}

func (RecentWalk) most() int {
	return 50
}

func (RecentWalk) mostWaiting() int {
	return 2000
}

func NewRecentWalk() *RecentWalk {
	return &RecentWalk{limits: Limits{Scanned: 200000, Time: 5 * time.Second}}
}

func (walk *RecentWalk) Newest(places []RecentPlace) []RecentFile {
	walk.files, walk.started = []RecentFile{}, time.Now()
	walk.readAll(places)
	return walk.newest()
}

func (walk *RecentWalk) readAll(places []RecentPlace) {
	for _, place := range places {
		walk.read(place)
	}
}

func (walk *RecentWalk) read(place RecentPlace) {
	walk.add(place, "", place.Start.Files)
	walk.stack = slices.Clone(place.Start.Folders)
	walk.readStack(place)
}

func (walk *RecentWalk) readStack(place RecentPlace) {
	for len(walk.stack) > 0 {
		folder := walk.stack[len(walk.stack)-1]
		walk.stack = walk.stack[:len(walk.stack)-1]
		walk.readFolder(place, folder)
	}
}

func (walk *RecentWalk) readFolder(place RecentPlace, folder StartFolder) {
	entries := walk.entries(folder.Real)
	walk.add(place, folder.Shown, walk.filesOf(entries))
	walk.stack = append(walk.stack, walk.foldersOf(folder, entries)...)
}

func (walk *RecentWalk) add(place RecentPlace, folder string, items []browse.ItemView) {
	for _, item := range items {
		walk.files = append(walk.files, RecentFile{Drive: place.Drive, Place: place.Title, Folder: folder, Item: item})
	}
	walk.prune()
}

func (walk *RecentWalk) prune() {
	if len(walk.files) > walk.mostWaiting() {
		walk.files = walk.newest()
	}
}

func (walk *RecentWalk) newest() []RecentFile {
	slices.SortStableFunc(walk.files, func(first RecentFile, second RecentFile) int {
		return cmp.Compare(walk.changed(second), walk.changed(first))
	})
	return walk.files[:min(len(walk.files), walk.most())]
}

func (RecentWalk) changed(file RecentFile) int64 {
	if file.Item.ModifiedSeconds == nil {
		return -1
	}
	return *file.Item.ModifiedSeconds
}

func (walk *RecentWalk) left() uint64 {
	if time.Since(walk.started) >= walk.limits.Time {
		return 0
	}
	return walk.limits.Scanned - min(walk.scanned, walk.limits.Scanned)
}

func (walk *RecentWalk) entries(folder string) []os.DirEntry {
	found, _ := os.ReadDir(folder)
	shown := slices.DeleteFunc(found, walk.hidden)
	kept := shown[:min(uint64(len(shown)), walk.left())]
	walk.scanned += uint64(len(kept))
	return kept
}

func (RecentWalk) hidden(entry os.DirEntry) bool {
	return strings.HasPrefix(entry.Name(), ".") || (browse.ItemNames{}).IsWharfs(entry.Name())
}

func (walk *RecentWalk) filesOf(entries []os.DirEntry) []browse.ItemView {
	files := []browse.ItemView{}
	for _, entry := range entries {
		files = append(files, walk.fileOf(entry)...)
	}
	return files
}

func (RecentWalk) fileOf(entry os.DirEntry) []browse.ItemView {
	info, err := entry.Info()
	if err != nil || info.IsDir() {
		return nil
	}
	return browse.FolderReader{}.ViewOfEntry(entry.Name(), info)
}

func (walk *RecentWalk) foldersOf(folder StartFolder, entries []os.DirEntry) []StartFolder {
	made := []StartFolder{}
	for _, entry := range entries {
		made = append(made, walk.folderOf(folder, entry)...)
	}
	return made
}

func (walk *RecentWalk) folderOf(folder StartFolder, entry os.DirEntry) []StartFolder {
	full := filepath.Join(folder.Real, entry.Name())
	if !walk.opens(entry, full) {
		return nil
	}
	return []StartFolder{{Real: full, Shown: strings.TrimPrefix(folder.Shown+"/"+entry.Name(), "/")}}
}

func (RecentWalk) opens(entry os.DirEntry, full string) bool {
	return entry.IsDir() && !(changes.DiskImage{}).IsBundle(full)
}
