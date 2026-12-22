package volumes

import "os"

type SystemMounts struct{}

func (SystemMounts) tablePath() string {
	return "/proc/self/mounts"
}

func (mounts SystemMounts) NetworkMounts() []string {
	text, _ := os.ReadFile(mounts.tablePath())
	found := []string{}
	for _, path := range (LinuxTable{}).NetworkPaths(string(text)) {
		found = append(found, mounts.existing(path)...)
	}
	return found
}

func (SystemMounts) existing(path string) []string {
	info, err := os.Stat(path)
	if err != nil || !info.IsDir() {
		return []string{}
	}
	return []string{path}
}
