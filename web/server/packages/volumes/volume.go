package volumes

import "path/filepath"

type Volume struct {
	Name  string
	Path  string
	Space *Space
}

func VolumeAt(path string, space *Space) Volume {
	return Volume{Name: filepath.Base(path), Path: path, Space: space}
}
