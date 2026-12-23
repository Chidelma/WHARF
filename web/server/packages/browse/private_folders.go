package browse

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
)

type PrivateFolders struct {
	folders []string
	names   []string
	files   []os.FileInfo
}

func NewPrivateFolders(written []string) PrivateFolders {
	private := PrivateFolders{}
	return PrivateFolders{folders: private.allForms(written), names: private.namesOf(written), files: private.filesOf(written)}
}

func (PrivateFolders) systemAreas() []string {
	return []string{"/dev", "/proc", "/sys", "/.vol", "/.nofollow", "/.resolve"}
}

func (private PrivateFolders) WithSystemAreas() PrivateFolders {
	private.folders = slices.Concat(private.folders, private.systemAreas())
	return private
}

func (private PrivateFolders) Covers(root string, path string) bool {
	joined := filepath.Join(root, path)
	return slices.Contains([]bool{private.holdsByName(joined), private.holdsByFile(joined)}, true)
}

func (private PrivateFolders) Hides(entry string) bool {
	return slices.Contains([]bool{private.lists(entry), private.isAnotherPath(entry)}, true)
}

func (private PrivateFolders) allForms(written []string) []string {
	folders := []string{}
	for _, folder := range written {
		folders = append(folders, private.forms(folder)...)
	}
	return folders
}

func (PrivateFolders) namesOf(written []string) []string {
	names := []string{}
	for _, folder := range written {
		names = append(names, strings.ToLower(filepath.Base(folder)))
	}
	return names
}

func (PrivateFolders) filesOf(written []string) []os.FileInfo {
	files := []os.FileInfo{}
	for _, folder := range written {
		info, _ := os.Stat(folder)
		files = append(files, info)
	}
	return files
}

func (PrivateFolders) forms(folder string) []string {
	real, err := filepath.EvalSymlinks(folder)
	if err != nil {
		return []string{strings.ToLower(filepath.Clean(folder))}
	}
	return []string{strings.ToLower(filepath.Clean(folder)), strings.ToLower(real)}
}

func (private PrivateFolders) holdsByName(path string) bool {
	return slices.ContainsFunc(private.forms(path), private.insideAny)
}

func (private PrivateFolders) insideAny(path string) bool {
	return slices.ContainsFunc(private.folders, func(folder string) bool {
		return PathRule{}.Inside(folder, path)
	})
}

func (private PrivateFolders) holdsByFile(path string) bool {
	return slices.ContainsFunc(private.upward(path), private.isTheFile)
}

func (PrivateFolders) upward(path string) []string {
	found := []string{}
	for ; path != filepath.Dir(path); path = filepath.Dir(path) {
		found = append(found, path)
	}
	return found
}

func (private PrivateFolders) isTheFile(path string) bool {
	info, _ := os.Stat(path)
	return slices.ContainsFunc(private.files, func(known os.FileInfo) bool {
		return os.SameFile(known, info)
	})
}

func (private PrivateFolders) lists(entry string) bool {
	return slices.Contains(private.folders, strings.ToLower(filepath.Clean(entry)))
}

func (private PrivateFolders) isAnotherPath(entry string) bool {
	return slices.ContainsFunc(private.namedAlike(entry), private.isTheFile)
}

func (private PrivateFolders) namedAlike(entry string) []string {
	if !slices.Contains(private.names, strings.ToLower(filepath.Base(entry))) {
		return []string{}
	}
	return []string{entry}
}
