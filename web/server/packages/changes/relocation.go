package changes

import (
	"errors"
	"io"
	"os"
	"syscall"
)

type Relocation struct{}

func (relocation Relocation) Run(from string, to string) error {
	return relocation.after(os.Rename(from, to), from, to)
}

func (relocation Relocation) after(err error, from string, to string) error {
	if errors.Is(err, syscall.EXDEV) {
		return relocation.copyThenRemove(from, to)
	}
	return err
}

func (relocation Relocation) copyThenRemove(from string, to string) error {
	err := relocation.copyItem(from, to)
	if err != nil {
		os.RemoveAll(to)
		return err
	}
	return os.RemoveAll(from)
}

func (relocation Relocation) copyItem(from string, to string) error {
	info, err := os.Lstat(from)
	if err != nil {
		return err
	}
	return relocation.copyOfKind(info, from, to)
}

func (relocation Relocation) copyOfKind(info os.FileInfo, from string, to string) error {
	switch {
	case info.IsDir():
		return os.CopyFS(to, os.DirFS(from))
	case info.Mode().IsRegular():
		return relocation.copyFile(from, to, info.Mode().Perm())
	}
	return &os.PathError{Op: "copy", Path: from, Err: os.ErrInvalid}
}

func (Relocation) copyFile(from string, to string, mode os.FileMode) error {
	input, err := os.Open(from)
	if err != nil {
		return err
	}
	defer input.Close()
	output, err := os.OpenFile(to, os.O_CREATE|os.O_EXCL|os.O_WRONLY, mode)
	if err != nil {
		return err
	}
	_, err = io.Copy(output, input)
	return errors.Join(err, output.Sync(), output.Close())
}
