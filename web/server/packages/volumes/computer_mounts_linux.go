package volumes

import "os"

type ComputerMounts struct{}

func (ComputerMounts) TopName() string {
	return "Computer"
}

func (mounts ComputerMounts) Mounts() []string {
	text, _ := os.ReadFile(SystemMounts{}.tablePath())
	return mounts.present((LinuxTable{}).ComputerPaths(string(text)))
}

func (ComputerMounts) present(paths []string) []string {
	found := []string{}
	for _, path := range paths {
		found = append(found, SystemMounts{}.existing(path)...)
	}
	return found
}
