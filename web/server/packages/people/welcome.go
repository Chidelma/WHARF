package people

import (
	"errors"
	"net/http"

	"wharf/accounts"
	"wharf/caller"
	"wharf/drives"
	"wharf/settings"
	"wharf/volumes"
)

type Welcome struct {
	catalog drives.Catalog
	store   accounts.AccountStore
}

func NewWelcome(found settings.ServerSettings, mounts []string) Welcome {
	catalog := drives.NewCatalog(found, drives.NewMountCheck(mounts))
	return Welcome{catalog: catalog, store: accounts.NewAccountStore(found.Folder)}
}

func FromRequest(request *http.Request) caller.Who {
	found, err := settings.FromEnvironment()
	if err != nil {
		return caller.Who{Problem: err.Error()}
	}
	who := caller.NewFinder(found).Find(request)
	return NewWelcome(found, volumes.SystemVolumes().MountPaths()).Of(who)
}

func (Welcome) noVaults() error {
	return errors.New("new vaults cannot be made on this server yet, ask the person who runs it")
}

func (welcome Welcome) Of(who caller.Who) caller.Who {
	if who.Admin || who.Name == "" {
		return who
	}
	return welcome.person(who.Name)
}

func (welcome Welcome) person(name string) caller.Who {
	account, err := welcome.account(name, welcome.catalog.PeopleDrives())
	if err != nil {
		return caller.Who{Problem: err.Error()}
	}
	return caller.Who{Name: account.Name, Admin: account.Admin}
}

func (welcome Welcome) account(name string, drives []string) (accounts.Account, error) {
	if len(drives) == 0 {
		return accounts.Account{}, welcome.noVaults()
	}
	return welcome.store.Visit(name, drives)
}
