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
	return lock.opened(func(file *os.File) error {
		return lock.whileLocked(file, syscall.LOCK_EX, work)
	})
}

func (lock FileLock) HoldIfFree(work func() error) error {
	err := lock.opened(func(file *os.File) error {
		return lock.whileLocked(file, syscall.LOCK_EX|syscall.LOCK_NB, work)
	})
	return lock.unlessBusy(err)
}

func (FileLock) unlessBusy(err error) error {
	if errors.Is(err, syscall.EWOULDBLOCK) {
		return nil
	}
	return err
}

func (lock FileLock) opened(work func(*os.File) error) error {
	err := os.MkdirAll(filepath.Dir(lock.path), 0o700)
	if err != nil {
		return err
	}
	file, err := os.OpenFile(lock.path, os.O_CREATE|os.O_RDWR, 0o600)
	if err != nil {
		return err
	}
	defer file.Close()
	return work(file)
}

func (FileLock) whileLocked(file *os.File, way int, work func() error) error {
	err := syscall.Flock(int(file.Fd()), way)
	if err != nil {
		return err
	}
	return errors.Join(work(), syscall.Flock(int(file.Fd()), syscall.LOCK_UN))
}
