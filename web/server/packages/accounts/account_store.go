package accounts

import (
	"errors"
	"os"
	"path/filepath"
	"syscall"

	"wharf/problem"
)

type AccountStore struct {
	file PrivateFile
	lock string
}

func (AccountStore) fileName() string {
	return "accounts.json"
}

func (AccountStore) lockName() string {
	return "accounts.lock"
}

func NewAccountStore(folder string) AccountStore {
	store := AccountStore{}
	return AccountStore{file: NewPrivateFile(filepath.Join(folder, store.fileName())), lock: filepath.Join(folder, store.lockName())}
}

func (store AccountStore) Book() (AccountBook, error) {
	book := AccountBook{Accounts: []Account{}}
	return book, store.file.Read(&book)
}

func (store AccountStore) Change(change func(AccountBook) AccountBook) error {
	lock, err := store.takeLock()
	if err != nil {
		return problem.Messages{}.AccountsNotSaved(err)
	}
	defer lock.Close()
	return store.changeLocked(change)
}

func (store AccountStore) changeLocked(change func(AccountBook) AccountBook) error {
	book, err := store.Book()
	if err != nil {
		return problem.Messages{}.AccountsNotSaved(err)
	}
	return store.written(change(book))
}

func (store AccountStore) written(book AccountBook) error {
	if err := store.file.Write(book); err != nil {
		return problem.Messages{}.AccountsNotSaved(err)
	}
	return nil
}

func (store AccountStore) Visit(name string, drives []string) (Account, error) {
	trimmed, err := AccountName{}.CheckNetwork(name)
	if err != nil {
		return Account{}, err
	}
	return store.lockedJoin(trimmed, drives)
}

func (store AccountStore) lockedJoin(name string, drives []string) (Account, error) {
	lock, err := store.takeLock()
	if err != nil {
		return Account{}, store.notSaved(err)
	}
	defer lock.Close()
	book, err := store.Book()
	if err != nil {
		return Account{}, store.notSaved(err)
	}
	return store.join(book, name, drives)
}

func (store AccountStore) takeLock() (*os.File, error) {
	if err := os.MkdirAll(filepath.Dir(store.lock), 0o755); err != nil {
		return nil, err
	}
	lock, err := os.OpenFile(store.lock, os.O_CREATE|os.O_RDWR, 0o600)
	if err != nil {
		return nil, err
	}
	return lock, syscall.Flock(int(lock.Fd()), syscall.LOCK_EX)
}

func (store AccountStore) join(book AccountBook, name string, drives []string) (Account, error) {
	if account, found := book.Find(name); found {
		return account, nil
	}
	if err := store.openVaults(name, drives); err != nil {
		return Account{}, store.notSaved(errors.New("the vault folder cannot be made: " + problem.OsError{}.Text(err)))
	}
	account := Account{Name: name}
	return account, store.saved(book.With(account))
}

func (store AccountStore) openVaults(name string, drives []string) error {
	for _, drive := range drives {
		if err := (VaultFolder{}).Open(drive, name); err != nil {
			return err
		}
	}
	return nil
}

func (store AccountStore) saved(book AccountBook) error {
	if err := store.file.Write(book); err != nil {
		return store.notSaved(err)
	}
	return nil
}

func (AccountStore) notSaved(err error) error {
	return errors.New("the accounts cannot be saved: " + problem.OsError{}.Text(err))
}
