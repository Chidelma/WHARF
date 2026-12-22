package browse

import (
	"path/filepath"
	"slices"
	"strings"
)

type PrivateFolders struct {
	folders []string
}

func NewPrivateFolders(written []string) PrivateFolders {
	folders := []string{}
	for _, folder := range written {
		folders = append(folders, PrivateFolders{}.forms(folder)...)
	}
	return PrivateFolders{folders: folders}
}

func (PrivateFolders) forms(folder string) []string {
	real, err := filepath.EvalSymlinks(folder)
	if err != nil {
		return []string{strings.ToLower(filepath.Clean(folder))}
	}
	return []string{strings.ToLower(filepath.Clean(folder)), strings.ToLower(real)}
}

func (private PrivateFolders) Covers(root string, path string) bool {
	joined := filepath.Join(root, path)
	return slices.ContainsFunc(private.forms(joined), private.insideAny)
}

func (private PrivateFolders) Hides(entry string) bool {
	return slices.Contains(private.folders, strings.ToLower(filepath.Clean(entry)))
}

func (private PrivateFolders) insideAny(path string) bool {
	return slices.ContainsFunc(private.folders, func(folder string) bool {
		return PathRule{}.Inside(folder, path)
	})
}
