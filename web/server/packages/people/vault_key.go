package people

import (
	"wharf/accounts"
	"wharf/drives"
)

type VaultKey struct{}

func (VaultKey) start() string {
	return "vault-"
}

func (key VaultKey) Of(name string) string {
	return key.start() + drives.DriveKey{}.Of(accounts.AccountName{}.Key(name))
}
