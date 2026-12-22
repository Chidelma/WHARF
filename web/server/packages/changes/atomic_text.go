package changes

import (
	"errors"
	"os"
)

type AtomicText struct{}

func (AtomicText) ending() string {
	return ".tmp"
}

func (texts AtomicText) Write(path string, text string) error {
	temporary := path + texts.ending()
	err := texts.written(temporary, text)
	if err != nil {
		return err
	}
	return os.Rename(temporary, path)
}

func (AtomicText) written(path string, text string) error {
	file, err := os.OpenFile(path, os.O_CREATE|os.O_TRUNC|os.O_WRONLY, 0o644)
	if err != nil {
		return err
	}
	_, err = file.WriteString(text)
	return errors.Join(err, file.Sync(), file.Close())
}
