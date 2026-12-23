package volumes

import (
	"os"
	"path/filepath"
	"slices"
	"syscall"
)

type ComputerMounts struct{}

func (ComputerMounts) volumesFolder() string {
	return "/Volumes"
}

func (ComputerMounts) top() string {
	return "/"
}

func (ComputerMounts) usualName() string {
	return "Macintosh HD"
}

func (mounts ComputerMounts) Mounts() []string {
	return mounts.disks(SystemMounts{}.table())
}

func (mounts ComputerMounts) TopName() string {
	entries, _ := os.ReadDir(mounts.volumesFolder())
	return mounts.nameAt(entries, slices.IndexFunc(entries, mounts.leadsToTop))
}

func (mounts ComputerMounts) disks(table []syscall.Statfs_t) []string {
	found := []string{}
	for _, mount := range table {
		found = append(found, mounts.diskPath(mount.Flags, SystemMounts{}.pathOf(mount))...)
	}
	return found
}

func (mounts ComputerMounts) diskPath(flags uint32, path string) []string {
	if slices.Contains([]bool{mounts.listed(flags), mounts.browsable(path)}, false) {
		return []string{}
	}
	return []string{path}
}

func (ComputerMounts) listed(flags uint32) bool {
	table := SystemMounts{}
	return flags&(table.localFlag()|table.hiddenFlag()) == table.localFlag()
}

func (mounts ComputerMounts) browsable(path string) bool {
	return slices.Contains([]bool{path == mounts.top(), filepath.Dir(path) == mounts.volumesFolder()}, true)
}

func (mounts ComputerMounts) leadsToTop(entry os.DirEntry) bool {
	target, _ := os.Readlink(filepath.Join(mounts.volumesFolder(), entry.Name()))
	return target == mounts.top()
}

func (mounts ComputerMounts) nameAt(entries []os.DirEntry, index int) string {
	if index < 0 {
		return mounts.usualName()
	}
	return entries[index].Name()
}
