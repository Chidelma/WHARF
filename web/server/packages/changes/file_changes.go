package changes

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"time"

	"wharf/problem"
)

type FileChanges struct{}

func (changes FileChanges) NewFolder(root string, folder string, name string) (string, error) {
	drive, err := OpenDriveRoot(root)
	if err != nil {
		return "", err
	}
	item, err := drive.NewItem(folder, name)
	if err != nil {
		return "", Failure{}.Of(err)
	}
	return item.Relative, changes.made(os.Mkdir(item.Full(), 0o755), item)
}

func (changes FileChanges) Rename(root string, path string, name string) (string, error) {
	drive, err := OpenDriveRoot(root)
	if err != nil {
		return "", err
	}
	item, err := drive.Item(path)
	if err != nil {
		return "", Failure{}.Of(err)
	}
	target := filepath.Join(item.Parent, name)
	err = changes.renamable(item, target, name)
	if err != nil {
		return "", err
	}
	return drive.RelativeOf(target), Failure{}.Of(os.Rename(item.Full(), target))
}

func (changes FileChanges) Trash(root string, paths []string, leave func(string) error) ([]string, error) {
	drive, err := OpenDriveRoot(root)
	if err != nil {
		return nil, err
	}
	bin := OpenTrashBin(drive)
	now := uint64(time.Now().Unix())
	err = bin.Purge(now)
	if err != nil {
		return nil, Failure{}.Of(err)
	}
	items, err := changes.itemsOf(drive, paths)
	if err != nil {
		return nil, err
	}
	return changes.putAway(root, bin, items, now, leave)
}

func (changes FileChanges) Present(root string, paths []string) error {
	drive, err := OpenDriveRoot(root)
	if err != nil {
		return err
	}
	_, err = changes.itemsOf(drive, paths)
	return err
}

func (FileChanges) TrashList(root string) ([]TrashRecord, error) {
	drive, err := OpenDriveRoot(root)
	if err != nil {
		return nil, err
	}
	return OpenTrashBin(drive).List(), nil
}

func (FileChanges) Restore(root string, ids []string) ([]string, error) {
	drive, err := OpenDriveRoot(root)
	if err != nil {
		return nil, err
	}
	restored, err := OpenTrashBin(drive).Restore(ids)
	return restored, Failure{}.Of(err)
}

func (FileChanges) EmptyTrash(root string) error {
	drive, err := OpenDriveRoot(root)
	if err != nil {
		return err
	}
	err = OpenTrashBin(drive).Clear()
	UnfinishedWork{}.RemoveOld(drive.Real(), time.Now())
	return Failure{}.Of(err)
}

func (FileChanges) made(err error, item ItemPath) error {
	if errors.Is(err, fs.ErrExist) {
		return problem.Messages{}.Clash([]string{item.Name})
	}
	return Failure{}.Of(err)
}

func (changes FileChanges) renamable(item ItemPath, target string, name string) error {
	err := ItemName{}.Check(name)
	if err != nil {
		return err
	}
	return changes.free(item.Full(), target, name)
}

func (changes FileChanges) free(source string, target string, name string) error {
	_, err := os.Lstat(target)
	if err == nil && !changes.same(source, target) {
		return problem.Messages{}.Clash([]string{name})
	}
	return nil
}

func (FileChanges) itemsOf(drive DriveRoot, paths []string) ([]ItemPath, error) {
	items := []ItemPath{}
	for _, path := range paths {
		item, err := drive.Item(path)
		if err != nil {
			return nil, Failure{}.Of(err)
		}
		items = append(items, item)
	}
	return items, nil
}

func (changes FileChanges) putAway(root string, bin TrashBin, items []ItemPath, now uint64, leave func(string) error) ([]string, error) {
	gone := []string{}
	for _, item := range items {
		record, err := changes.putOne(root, bin, item, now, leave)
		if err != nil {
			return nil, err
		}
		gone = append(gone, record.Path)
	}
	return gone, nil
}

func (FileChanges) putOne(root string, bin TrashBin, item ItemPath, now uint64, leave func(string) error) (TrashRecord, error) {
	err := leave(filepath.Join(root, item.Relative))
	if err != nil {
		return TrashRecord{}, err
	}
	record, err := bin.Put(item, now)
	return record, Failure{}.Of(err)
}

func (FileChanges) same(source string, target string) bool {
	first, err := os.Stat(source)
	second, otherErr := os.Stat(target)
	return err == nil && otherErr == nil && os.SameFile(first, second)
}
