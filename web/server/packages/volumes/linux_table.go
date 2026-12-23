package volumes

import (
	"slices"
	"strings"
)

type LinuxTable struct{}

func (LinuxTable) fieldCount() int {
	return 3
}

func (LinuxTable) networkSystems() []string {
	return []string{"nfs", "nfs4", "cifs", "smb3", "smbfs", "afpfs", "davfs", "fuse.sshfs", "fuse.rclone"}
}

func (LinuxTable) diskSystems() []string {
	return []string{
		"ext2", "ext3", "ext4", "xfs", "btrfs", "bcachefs", "f2fs", "jfs", "zfs", "vfat", "exfat",
		"ntfs", "ntfs3", "fuseblk", "hfsplus", "apfs",
	}
}

func (LinuxTable) separator() string {
	return "/"
}

func (LinuxTable) tuckedPlaces() []string {
	return []string{"/boot", "/snap", "/var/lib"}
}

func (LinuxTable) escapes() *strings.Replacer {
	return strings.NewReplacer(`\040`, " ", `\011`, "\t", `\012`, "\n", `\134`, `\`)
}

func (table LinuxTable) NetworkPaths(text string) []string {
	return table.paths(text, table.networkPath)
}

func (table LinuxTable) ComputerPaths(text string) []string {
	return table.paths(text, table.computerPath)
}

func (LinuxTable) paths(text string, pick func([]string) []string) []string {
	found := []string{}
	for _, line := range strings.Split(text, "\n") {
		found = append(found, pick(strings.Fields(line))...)
	}
	return found
}

func (table LinuxTable) networkPath(fields []string) []string {
	if len(fields) < table.fieldCount() || !slices.Contains(table.networkSystems(), fields[2]) {
		return []string{}
	}
	return []string{table.pathOf(fields)}
}

func (table LinuxTable) computerPath(fields []string) []string {
	if len(fields) < table.fieldCount() || !slices.Contains(table.diskSystems(), fields[2]) {
		return []string{}
	}
	return slices.DeleteFunc([]string{table.pathOf(fields)}, table.tucked)
}

func (table LinuxTable) pathOf(fields []string) string {
	return table.escapes().Replace(fields[1])
}

func (table LinuxTable) tucked(path string) bool {
	return slices.ContainsFunc(table.tuckedPlaces(), func(place string) bool {
		return strings.HasPrefix(path+table.separator(), place+table.separator())
	})
}
