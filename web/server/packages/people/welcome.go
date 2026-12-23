package people

import (
	"errors"
	"net/http"
	"time"

	"wharf/accounts"
	"wharf/caller"
	"wharf/computer"
	"wharf/drives"
	"wharf/settings"
	"wharf/visits"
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
	door := caller.OpenKeyDoor(found.Folder)
	welcome := NewWelcome(found, volumes.SystemVolumes().MountPaths())
	given := caller.BearerKey{}.Read(request)
	finder := caller.NewFinder(found)
	welcome.note(given, visits.NewVisitBook(found.Folder), finder, request)
	return welcome.at(door, computer.NewSessions(found.Folder, time.Now), finder, request)
}

func (Welcome) note(given string, book visits.VisitBook, finder caller.Finder, request *http.Request) {
	if given == "" {
		book.Note(finder.ProxyAddress(request), request.Header, time.Now().Unix())
	}
}

func (welcome Welcome) at(door caller.KeyDoor, sessions computer.Sessions, finder caller.Finder, request *http.Request) caller.Who {
	given := caller.BearerKey{}.Read(request)
	switch {
	case given != "":
		return door.Of(given)
	case sessions.Knows(computer.Cookie{}.Read(request)):
		return welcome.atComputer(finder.NetworkName(request))
	}
	return welcome.Of(finder.Find(request))
}

func (Welcome) atComputer(name string) caller.Who {
	return caller.Who{Name: name, Admin: true, Machine: true}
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
