package volumes

import "syscall"

type SystemSpace struct{}

func (SystemSpace) SpaceOf(path string) *Space {
	var status syscall.Statfs_t
	if syscall.Statfs(path, &status) != nil {
		return nil
	}
	block := uint64(status.Frsize)
	return &Space{TotalBytes: block * status.Blocks, FreeBytes: block * status.Bavail}
}
