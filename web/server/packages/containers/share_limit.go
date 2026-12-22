package containers

import (
	"wharf/browse"
	"wharf/problem"
)

type ShareLimit struct{}

func (limits ShareLimit) Check(root string, base string, real string) error {
	limit, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealItem(root, base)
	if err != nil {
		return err
	}
	return limits.inside(limit, real)
}

func (ShareLimit) inside(limit string, real string) error {
	if !(browse.PathRule{}).Inside(limit, real) {
		return problem.Messages{}.Outside()
	}
	return nil
}
