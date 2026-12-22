package volumes

import (
	"bytes"
	"syscall"
)

type SystemMounts struct{}

func (SystemMounts) localFlag() uint32 {
	return 0x00001000
}

func (SystemMounts) hiddenFlag() uint32 {
	return 0x00100000
}

func (SystemMounts) noWait() int {
	return 2
}

func (mounts SystemMounts) NetworkMounts() []string {
	found := []string{}
	for _, mount := range mounts.table() {
		found = append(found, mounts.networkPath(mount)...)
	}
	return found
}

func (mounts SystemMounts) networkPath(mount syscall.Statfs_t) []string {
	if mount.Flags&(mounts.localFlag()|mounts.hiddenFlag()) != 0 {
		return []string{}
	}
	return []string{mounts.pathOf(mount)}
}

func (mounts SystemMounts) table() []syscall.Statfs_t {
	count, _ := syscall.Getfsstat(nil, mounts.noWait())
	table := make([]syscall.Statfs_t, max(count, 0))
	filled, _ := syscall.Getfsstat(table, mounts.noWait())
	return table[:max(filled, 0)]
}

func (SystemMounts) pathOf(mount syscall.Statfs_t) string {
	name := make([]byte, 0, len(mount.Mntonname))
	for _, letter := range mount.Mntonname {
		name = append(name, byte(letter))
	}
	return string(bytes.TrimRight(name, "\x00"))
}
