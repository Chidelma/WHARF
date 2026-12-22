package changes

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
)

type DiskImage struct{}

func (DiskImage) ending() string {
	return ".sparsebundle"
}

func (DiskImage) bands() string {
	return "bands"
}

func (images DiskImage) Holds(path string) bool {
	return slices.ContainsFunc(images.ancestors(path), images.isBundle)
}

func (DiskImage) ancestors(path string) []string {
	found := []string{}
	for folder := path; folder != filepath.Dir(folder); folder = filepath.Dir(folder) {
		found = append(found, folder)
	}
	return found
}

func (images DiskImage) isBundle(folder string) bool {
	info, err := os.Stat(filepath.Join(folder, images.bands()))
	return strings.HasSuffix(strings.ToLower(filepath.Base(folder)), images.ending()) && err == nil && info.IsDir()
}
