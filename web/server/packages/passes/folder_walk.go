package passes

import (
	"context"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"wharf/problem"
)

type FolderWalk struct {
	root    string
	rules   IgnoreRules
	scan    FolderScan
	pending []string
}

func NewFolderWalk(root string, rules IgnoreRules) *FolderWalk {
	return &FolderWalk{root: root, rules: rules, scan: FolderScan{Files: map[string]LocalFile{}}}
}

func (walk *FolderWalk) Run(waiting context.Context) (FolderScan, error) {
	entries, err := os.ReadDir(walk.root)
	if err != nil {
		return walk.scan, fmt.Errorf("could not open the folder %s: %s", walk.root, problem.OsError{}.Text(err))
	}
	walk.visitAll("", entries)
	walk.readPending(waiting)
	return walk.scan, waiting.Err()
}

func (walk *FolderWalk) readPending(waiting context.Context) {
	for len(walk.pending) > 0 && waiting.Err() == nil {
		folder := walk.pending[len(walk.pending)-1]
		walk.pending = walk.pending[:len(walk.pending)-1]
		entries, err := os.ReadDir(filepath.Join(walk.root, folder))
		walk.visitAll(folder+"/", entries)
		walk.noteUnreadable(folder, err)
	}
}

func (walk *FolderWalk) visitAll(parent string, entries []fs.DirEntry) {
	for _, entry := range entries {
		walk.visit(parent+entry.Name(), entry)
	}
}

func (walk *FolderWalk) visit(path string, entry fs.DirEntry) {
	if walk.ignores(entry) {
		return
	}
	walk.keep(path, entry)
}

func (walk *FolderWalk) ignores(entry fs.DirEntry) bool {
	return walk.rules.IgnoresName(entry.Name()) || (entry.Type().IsRegular() && walk.rules.IsTemporaryName(entry.Name()))
}

func (walk *FolderWalk) keep(path string, entry fs.DirEntry) {
	reason := SkipReason{}.Of(path, entry.Type())
	if reason != "" {
		walk.skip(strings.ToValidUTF8(path, "\uFFFD"), reason)
		return
	}
	walk.add(path, entry)
}

func (walk *FolderWalk) add(path string, entry fs.DirEntry) {
	if entry.IsDir() {
		walk.pending = append(walk.pending, path)
		return
	}
	walk.addFile(path, entry)
}

func (walk *FolderWalk) addFile(path string, entry fs.DirEntry) {
	about, err := entry.Info()
	if err != nil {
		walk.noteUnreadable(path, err)
		return
	}
	walk.scan.Files[path] = LocalFile{}.Of(about)
}

func (walk *FolderWalk) noteUnreadable(path string, err error) {
	if err != nil {
		walk.scan.Unreadable = append(walk.scan.Unreadable, path)
		walk.skip(path, "it could not be read: "+problem.OsError{}.Text(err))
	}
}

func (walk *FolderWalk) skip(path string, reason string) {
	walk.scan.Skipped = append(walk.scan.Skipped, path+": "+reason)
}
