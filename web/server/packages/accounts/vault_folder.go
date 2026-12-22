package accounts

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
)

type VaultFolder struct{}

func (VaultFolder) vaultsName() string {
	return "Vaults"
}

func (VaultFolder) mode() fs.FileMode {
	return 0o777
}

func (folders VaultFolder) Path(drive string, name string) string {
	return filepath.Join(drive, folders.vaultsName(), name)
}

func (folders VaultFolder) Open(drive string, name string) error {
	if err := folders.make(filepath.Join(drive, folders.vaultsName())); err != nil {
		return err
	}
	return folders.make(folders.Path(drive, name))
}

func (folders VaultFolder) make(path string) error {
	err := os.Mkdir(path, folders.mode())
	if errors.Is(err, fs.ErrExist) {
		return nil
	}
	return err
}

func (folders VaultFolder) OnDrive(drive string) string {
	return filepath.Join(drive, folders.vaultsName())
}

func (folders VaultFolder) MakeOnDrive(drive string) error {
	return os.MkdirAll(folders.OnDrive(drive), folders.mode())
}
