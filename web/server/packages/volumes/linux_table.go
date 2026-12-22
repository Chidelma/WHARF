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

func (LinuxTable) escapes() *strings.Replacer {
	return strings.NewReplacer(`\040`, " ", `\011`, "\t", `\012`, "\n", `\134`, `\`)
}

func (table LinuxTable) NetworkPaths(text string) []string {
	found := []string{}
	for _, line := range strings.Split(text, "\n") {
		found = append(found, table.networkPath(strings.Fields(line))...)
	}
	return found
}

func (table LinuxTable) networkPath(fields []string) []string {
	if len(fields) < table.fieldCount() || !slices.Contains(table.networkSystems(), fields[2]) {
		return []string{}
	}
	return []string{table.escapes().Replace(fields[1])}
}
