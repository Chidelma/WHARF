package s3

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
)

type KeyFolders struct{}

func (KeyFolders) mode() fs.FileMode {
	return 0o755
}

func (folders KeyFolders) Make(root string, parts []string) (string, error) {
	folder := root
	err := folders.walk(&folder, parts)
	return folder, err
}

func (folders KeyFolders) walk(folder *string, parts []string) error {
	for _, part := range parts {
		*folder = filepath.Join(*folder, part)
		err := folders.ensure(*folder)
		if err != nil {
			return err
		}
	}
	return nil
}

func (folders KeyFolders) ensure(folder string) error {
	info, err := os.Lstat(folder)
	switch {
	case errors.Is(err, fs.ErrNotExist):
		return folders.create(folder)
	case err != nil:
		return err
	case !info.IsDir():
		return Faults{}.NameInUse("A file or link is in the place of a folder in this key.")
	}
	return nil
}

func (folders KeyFolders) create(folder string) error {
	err := os.Mkdir(folder, folders.mode())
	return folders.unlessExists(err)
}

func (KeyFolders) unlessExists(err error) error {
	if errors.Is(err, fs.ErrExist) {
		return nil
	}
	return err
}
