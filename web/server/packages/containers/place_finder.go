package containers

import (
	"os"
	"slices"
	"strings"

	"wharf/archives"
	"wharf/browse"
	"wharf/problem"
)

type PlaceFinder struct{}

func (PlaceFinder) separator() string {
	return "/"
}

func (finder PlaceFinder) Find(root string, path string) (ArchivePlace, bool, error) {
	return finder.first(root, path, finder.openingPrefixes(path))
}

func (finder PlaceFinder) openingPrefixes(path string) []string {
	parts := strings.Split(path, finder.separator())
	prefixes := []string{}
	for end := 1; end <= len(parts); end++ {
		prefixes = append(prefixes, strings.Join(parts[:end], finder.separator()))
	}
	return slices.DeleteFunc(prefixes, finder.closed)
}

func (PlaceFinder) closed(prefix string) bool {
	return !archives.ArchiveKind{}.Opens(prefix)
}

func (finder PlaceFinder) first(root string, path string, prefixes []string) (ArchivePlace, bool, error) {
	for _, prefix := range prefixes {
		place, found, err := finder.at(root, path, prefix)
		if found || err != nil {
			return place, found, err
		}
	}
	return ArchivePlace{}, false, nil
}

func (finder PlaceFinder) at(root string, path string, prefix string) (ArchivePlace, bool, error) {
	file, err := finder.realFile(root, prefix)
	inner := strings.TrimLeft(path[len(prefix):], finder.separator())
	return ArchivePlace{File: file, Inner: inner}, file != "", err
}

func (finder PlaceFinder) realFile(root string, prefix string) (string, error) {
	err := finder.checkNotOwn(prefix)
	if err != nil {
		return "", err
	}
	real, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealItem(root, prefix)
	if err != nil {
		return "", err
	}
	return finder.fileOrNothing(real), nil
}

func (finder PlaceFinder) checkNotOwn(prefix string) error {
	if slices.ContainsFunc(strings.Split(prefix, finder.separator()), browse.ItemNames{}.IsWharfs) {
		return problem.Messages{}.FolderMissing()
	}
	return nil
}

func (PlaceFinder) fileOrNothing(real string) string {
	info, err := os.Stat(real)
	if err != nil || !info.Mode().IsRegular() {
		return ""
	}
	return real
}
