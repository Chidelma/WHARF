package changes

import (
	"os"
	"path/filepath"
	"strings"

	"wharf/browse"
	"wharf/problem"
)

type DriveRoot struct {
	real string
}

func OpenDriveRoot(root string) (DriveRoot, error) {
	real, err := filepath.EvalSymlinks(root)
	if err != nil {
		return DriveRoot{}, problem.Messages{}.FromOs(err)
	}
	return DriveRoot{real: real}, nil
}

func (root DriveRoot) Real() string {
	return root.real
}

func (root DriveRoot) Folder(path string) (string, error) {
	err := browse.RelativePath{}.Check(path)
	if err != nil {
		return "", err
	}
	real, err := filepath.EvalSymlinks(filepath.Join(root.real, path))
	if err != nil {
		return "", problem.Messages{}.FromOs(err)
	}
	return real, root.usable(real)
}

func (root DriveRoot) Item(path string) (ItemPath, error) {
	parent, name := root.split(path)
	err := root.checked(path)
	if err != nil {
		return ItemPath{}, err
	}
	item, err := root.NewItem(parent, name)
	if err != nil {
		return ItemPath{}, err
	}
	return item, root.present(item.Full())
}

func (root DriveRoot) NewItem(folder string, name string) (ItemPath, error) {
	err := ItemName{}.Check(name)
	if err != nil {
		return ItemPath{}, err
	}
	parent, err := root.Folder(folder)
	return ItemPath{Root: root.real, Parent: parent, Name: name, Relative: root.joined(folder, name)}, err
}

func (root DriveRoot) RelativeOf(path string) string {
	return strings.TrimPrefix(strings.TrimPrefix(path, root.real), string(filepath.Separator))
}

func (root DriveRoot) usable(real string) error {
	switch {
	case !browse.PathRule{}.Inside(root.real, real):
		return problem.Messages{}.Outside()
	case DiskImage{}.Holds(real):
		return problem.Messages{}.InContainer()
	}
	return root.folderOnly(real)
}

func (DriveRoot) folderOnly(real string) error {
	info, err := os.Stat(real)
	if err != nil || !info.IsDir() {
		return problem.Messages{}.NotAFolder()
	}
	return nil
}

func (DriveRoot) present(full string) error {
	_, err := os.Lstat(full)
	if err != nil {
		return problem.Messages{}.FromOs(err)
	}
	return nil
}

func (DriveRoot) checked(path string) error {
	if path == "" {
		return problem.Messages{}.BadPath()
	}
	return browse.RelativePath{}.Check(path)
}

func (DriveRoot) split(path string) (string, string) {
	index := strings.LastIndex(path, "/")
	if index < 0 {
		return "", path
	}
	return path[:index], path[index+1:]
}

func (DriveRoot) joined(folder string, name string) string {
	if folder == "" {
		return name
	}
	return folder + "/" + name
}
