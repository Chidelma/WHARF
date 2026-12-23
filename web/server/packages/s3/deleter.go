package s3

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"wharf/browse"
	"wharf/changes"
	"wharf/problem"
)

type Deleter struct {
	root changes.DriveRoot
}

func NewDeleter(root changes.DriveRoot) Deleter {
	return Deleter{root: root}
}

func (deleter Deleter) Delete(key string) error {
	path, err := ParseKeyPath(key)
	if err != nil {
		return nil
	}
	return deleter.remove(path, key)
}

func (deleter Deleter) remove(path KeyPath, key string) error {
	name := strings.Join(path.Parts(), path.separator())
	if path.IsFolderKey(key) {
		return deleter.removeFolder(name)
	}
	return deleter.removeFile(name)
}

func (deleter Deleter) removeFolder(name string) error {
	folder, err := deleter.root.Folder(name)
	return deleter.clearWhen(folder, err)
}

func (deleter Deleter) clearWhen(folder string, missing error) error {
	if missing == nil {
		deleter.clear(folder)
	}
	return nil
}

func (deleter Deleter) removeFile(name string) error {
	item, err := deleter.root.Item(name)
	if err != nil {
		return deleter.gone(err)
	}
	return deleter.removeRegular(item.Full())
}

func (Deleter) gone(err error) error {
	var missing *problem.NotFound
	var bad *problem.BadRequest
	if errors.As(err, &missing) || errors.As(err, &bad) {
		return nil
	}
	return err
}

func (deleter Deleter) removeRegular(file string) error {
	info, err := os.Lstat(file)
	if err != nil || !info.Mode().IsRegular() {
		return nil
	}
	return deleter.removed(file)
}

func (deleter Deleter) removed(file string) error {
	err := os.Remove(file)
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	NewNoteWriter(deleter.root.Real()).Forget(file)
	deleter.clear(filepath.Dir(file))
	return nil
}

func (deleter Deleter) clear(folder string) {
	for deleter.below(folder) && os.Remove(folder) == nil {
		folder = filepath.Dir(folder)
	}
}

func (deleter Deleter) below(folder string) bool {
	return folder != deleter.root.Real() && browse.PathRule{}.Inside(deleter.root.Real(), folder)
}
