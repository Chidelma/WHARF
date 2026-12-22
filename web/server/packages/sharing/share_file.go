package sharing

import (
	"bytes"
	"encoding/json"
	"path/filepath"

	"wharf/accounts"
	"wharf/changes"
	"wharf/problem"
)

type ShareFile struct {
	folder string
}

func NewShareFile(folder string) ShareFile {
	return ShareFile{folder: folder}
}

func (ShareFile) lockName() string {
	return ".shares.lock"
}

func (file ShareFile) Change(change func(ShareChanges)) error {
	err := changes.NewFileLock(filepath.Join(file.folder, file.lockName())).Hold(func() error {
		return file.changeLocked(change)
	})
	return file.saved(err)
}

func (file ShareFile) changeLocked(change func(ShareChanges)) error {
	book, err := ShareBook{}.Load(file.folder)
	if err != nil {
		return err
	}
	before, _ := json.Marshal(book)
	change(ShareChanges{book: &book})
	after, _ := json.Marshal(book)
	return file.writeWhen(!bytes.Equal(before, after), book)
}

func (file ShareFile) writeWhen(changed bool, book ShareBook) error {
	if !changed {
		return nil
	}
	return accounts.NewPrivateFile(filepath.Join(file.folder, book.fileName())).Write(book)
}

func (ShareFile) saved(err error) error {
	if err != nil {
		return problem.Messages{}.SharesNotSaved(err)
	}
	return nil
}
