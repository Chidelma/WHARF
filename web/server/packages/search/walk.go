package search

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"time"

	"wharf/browse"
	"wharf/changes"
)

type Walk struct {
	filter   Filter
	text     string
	start    Start
	send     func(Hit) error
	limits   Limits
	stack    []StartFolder
	scanned  uint64
	hits     int
	started  time.Time
	reported time.Time
}

func NewWalk(query Query, start Start, limits Limits, send func(Hit) error) *Walk {
	return &Walk{filter: NewFilter(query), text: query.Text, start: start, limits: limits, send: send}
}

func (walk *Walk) Run() error {
	walk.started, walk.reported = time.Now(), time.Now()
	finished := walk.searched()
	return walk.send(walk.hit("", nil, true, !finished))
}

func (walk *Walk) searched() bool {
	return walk.filter.Empty() || walk.everything()
}

func (walk *Walk) everything() bool {
	return walk.sharedFiles() && walk.folders()
}

func (walk *Walk) sharedFiles() bool {
	return !slices.ContainsFunc(walk.start.Files, func(file browse.ItemView) bool {
		return !walk.sendMatch([]browse.ItemView{file}, "")
	})
}

func (walk *Walk) folders() bool {
	walk.stack = slices.Clone(walk.start.Folders)
	for len(walk.stack) > 0 {
		if !walk.next() {
			return false
		}
	}
	return true
}

func (walk *Walk) next() bool {
	folder := walk.stack[len(walk.stack)-1]
	walk.stack = walk.stack[:len(walk.stack)-1]
	return walk.withinLimits() && walk.readFolder(folder)
}

func (walk *Walk) withinLimits() bool {
	return walk.hits < walk.limits.Hits && walk.scanned < walk.limits.Scanned && time.Since(walk.started) < walk.limits.Time
}

func (walk *Walk) readFolder(folder StartFolder) bool {
	entries, _ := os.ReadDir(folder.Real)
	slices.SortStableFunc(entries, func(first os.DirEntry, second os.DirEntry) int {
		return strings.Compare(second.Name(), first.Name())
	})
	return !slices.ContainsFunc(entries, func(entry os.DirEntry) bool {
		return !walk.lookAtShown(entry, folder)
	})
}

func (walk *Walk) lookAtShown(entry os.DirEntry, folder StartFolder) bool {
	full := filepath.Join(folder.Real, entry.Name())
	return walk.start.Private.Hides(full) || walk.lookAt(entry, full, folder.Shown)
}

func (walk *Walk) lookAt(entry os.DirEntry, full string, shown string) bool {
	walk.scanned++
	keepGoing := walk.withinLimits() && walk.report()
	found := walk.itemOf(entry)
	walk.remember(entry, full, shown)
	return keepGoing && walk.sendMatch(found, shown)
}

func (walk *Walk) itemOf(entry os.DirEntry) []browse.ItemView {
	info, err := entry.Info()
	if err != nil || (browse.ItemNames{}).IsWharfs(entry.Name()) {
		return nil
	}
	return browse.FolderReader{}.ViewOfEntry(entry.Name(), info)
}

func (walk *Walk) remember(entry os.DirEntry, full string, shown string) {
	if walk.opens(entry, full) {
		walk.stack = append(walk.stack, StartFolder{Real: full, Shown: walk.joined(shown, entry.Name())})
	}
}

func (walk *Walk) opens(entry os.DirEntry, full string) bool {
	return entry.IsDir() && !(browse.ItemNames{}).IsWharfs(entry.Name()) && !(changes.DiskImage{}).IsBundle(full)
}

func (Walk) joined(shown string, name string) string {
	return strings.TrimPrefix(shown+"/"+name, "/")
}

func (walk *Walk) sendMatch(found []browse.ItemView, shown string) bool {
	index := slices.IndexFunc(found, walk.filter.Matches)
	if index < 0 {
		return true
	}
	walk.hits++
	return walk.send(walk.hit(shown, &found[index], false, false)) == nil
}

func (walk *Walk) report() bool {
	if time.Since(walk.reported) < walk.limits.Report {
		return true
	}
	walk.reported = time.Now()
	return walk.send(walk.hit("", nil, false, false)) == nil
}

func (walk *Walk) hit(folder string, item *browse.ItemView, done bool, truncated bool) Hit {
	return Hit{Query: walk.text, Folder: folder, Item: item, Scanned: walk.scanned, Done: done, Truncated: truncated}
}
