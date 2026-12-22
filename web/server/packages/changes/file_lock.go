package changes

import (
	"errors"
	"os"
	"path/filepath"
	"syscall"
)

type FileLock struct {
	path string
}

func NewFileLock(path string) FileLock {
	return FileLock{path: path}
}

func (lock FileLock) Hold(work func() error) error {
	err := os.MkdirAll(filepath.Dir(lock.path), 0o700)
	if err != nil {
		return err
	}
	file, err := os.OpenFile(lock.path, os.O_CREATE|os.O_RDWR, 0o600)
	if err != nil {
		return err
	}
	defer file.Close()
	return lock.whileLocked(file, work)
}

func (FileLock) whileLocked(file *os.File, work func() error) error {
	err := syscall.Flock(int(file.Fd()), syscall.LOCK_EX)
	if err != nil {
		return err
	}
	return errors.Join(work(), syscall.Flock(int(file.Fd()), syscall.LOCK_UN))
}
