package apps

import (
	"errors"
	"io"
	"os"
	"path/filepath"

	"wharf/problem"
)

type AppFolder struct{}

func (AppFolder) parentName() string {
	return "Apps"
}

func (folders AppFolder) Of(drive string, app string) string {
	return filepath.Join(drive, folders.parentName(), app)
}

func (folders AppFolder) MakeNew(drive string, app string) error {
	folder := folders.Of(drive, app)
	err := os.MkdirAll(folder, 0o755)
	if err != nil {
		return folders.notMade(err)
	}
	empty, err := folders.isEmpty(folder)
	if err != nil {
		return folders.notMade(err)
	}
	return folders.inUseWhen(!empty, app)
}

func (folders AppFolder) isEmpty(folder string) (bool, error) {
	info, err := os.Lstat(folder)
	if err != nil || !info.IsDir() {
		return false, err
	}
	return folders.holdsNothing(folder)
}

func (AppFolder) holdsNothing(folder string) (bool, error) {
	opened, err := os.Open(folder)
	if err != nil {
		return false, err
	}
	defer opened.Close()
	_, err = opened.Readdirnames(1)
	return errors.Is(err, io.EOF), nil
}

func (AppFolder) notMade(err error) error {
	return problem.Messages{}.AppFolderNotMade(err)
}

func (AppFolder) inUseWhen(used bool, app string) error {
	if used {
		return problem.Messages{}.AppFolderInUse(app)
	}
	return nil
}
