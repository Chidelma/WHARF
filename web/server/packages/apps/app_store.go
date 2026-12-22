package apps

import (
	"bytes"
	"encoding/json"
	"path/filepath"

	"wharf/accounts"
	"wharf/changes"
	"wharf/problem"
)

type AppStore struct {
	path string
}

func (AppStore) fileName() string {
	return "apps.json"
}

func NewAppStore(folder string) AppStore {
	return AppStore{path: filepath.Join(folder, AppStore{}.fileName())}
}

func (store AppStore) Book() (AppBook, error) {
	book := AppBook{Apps: []App{}}
	err := accounts.NewPrivateFile(store.path).Read(&book)
	return book.complete(), store.unread(err)
}

func (store AppStore) Change(change func(*AppBook) error) error {
	return changes.LocalLock{}.For(store.path).Hold(func() error {
		return store.changeLocked(change)
	})
}

func (store AppStore) changeLocked(change func(*AppBook) error) error {
	book, err := store.Book()
	if err != nil {
		return err
	}
	before, _ := json.Marshal(book)
	err = change(&book)
	if err != nil {
		return err
	}
	return store.writeWhenNew(before, book)
}

func (store AppStore) writeWhenNew(before []byte, book AppBook) error {
	after, _ := json.Marshal(book)
	if bytes.Equal(before, after) {
		return nil
	}
	return store.saved(accounts.NewPrivateFile(store.path).Write(book))
}

func (AppStore) unread(err error) error {
	if err != nil {
		return problem.Messages{}.AppsUnreadable(err)
	}
	return nil
}

func (AppStore) saved(err error) error {
	if err != nil {
		return problem.Messages{}.AppsNotSaved(err)
	}
	return nil
}
