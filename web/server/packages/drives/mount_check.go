package drives

import (
	"path/filepath"
	"slices"
	"strings"
)

type MountCheck struct {
	mounts []string
}

func NewMountCheck(mounts []string) MountCheck {
	return MountCheck{mounts: mounts}
}

func (check MountCheck) Mounted(path string) bool {
	return slices.ContainsFunc(check.mounts, func(mount string) bool {
		return check.inside(mount, path)
	})
}

func (MountCheck) inside(mount string, path string) bool {
	relative, err := filepath.Rel(filepath.Clean(mount), filepath.Clean(path))
	return err == nil && relative != ".." && !strings.HasPrefix(relative, "../")
}
