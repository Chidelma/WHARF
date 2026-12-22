package containers

import (
	"slices"
	"strings"

	"wharf/browse"
	"wharf/problem"
)

type OwnNames struct{}

func (OwnNames) Check(path string) error {
	if slices.ContainsFunc(strings.Split(path, "/"), browse.ItemNames{}.IsWharfs) {
		return problem.Messages{}.FolderMissing()
	}
	return nil
}
