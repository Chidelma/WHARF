package people

import (
	"path/filepath"
	"slices"

	"wharf/accounts"
	"wharf/amounts"
	"wharf/apps"
	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
	"wharf/sharing"
	"wharf/volumes"
)

type Board struct {
	found   settings.ServerSettings
	list    volumes.VolumeList
	catalog drives.Catalog
}

func NewBoard(found settings.ServerSettings, list volumes.VolumeList) Board {
	catalog := drives.NewCatalog(found, drives.NewMountCheck(list.MountPaths()))
	return Board{found: found, list: list, catalog: catalog}
}

func OpenBoard() (Board, error) {
	found, err := settings.FromEnvironment()
	return NewBoard(found, volumes.SystemVolumes()), err
}

func (board Board) Report() (Report, error) {
	people, err := board.accounts()
	if err != nil {
		return Report{}, err
	}
	groups, err := apps.NewAppStore(board.found.Folder).Book()
	if err != nil {
		return Report{}, err
	}
	return Report{Drives: board.drives(board.list.Read(), groups), Limits: board.found.People.Limits, People: board.people(people)}, nil
}

func (board Board) SetDrive(id string, open bool) (Report, error) {
	return board.after(board.changeDrive(id, open))
}

func (board Board) SetLimits(fileBytes *int64) (Report, error) {
	limit, err := amounts.ByteCount{}.Optional(fileBytes)
	if err != nil {
		return Report{}, err
	}
	return board.after(board.file().SetLimits(settings.PeopleLimits{FileBytes: limit}))
}

func (board Board) SetAdmin(id string, admin bool) (Report, error) {
	name, err := board.nameOf(id)
	if err != nil {
		return Report{}, err
	}
	return board.after(board.store().Change(func(book accounts.AccountBook) accounts.AccountBook {
		return book.Marked(name, admin)
	}))
}

func (board Board) Remove(id string) (Report, error) {
	name, err := board.nameOf(id)
	if err != nil {
		return Report{}, err
	}
	err = sharing.NewShareFile(board.found.Folder).Change(func(changes sharing.ShareChanges) {
		changes.ForgetPerson(accounts.AccountName{}.Key(name))
	})
	if err != nil {
		return Report{}, err
	}
	return board.after(board.store().Change(func(book accounts.AccountBook) accounts.AccountBook {
		return book.Without(name)
	}))
}

func (board Board) store() accounts.AccountStore {
	return accounts.NewAccountStore(board.found.Folder)
}

func (board Board) file() settings.SettingsFile {
	return settings.NewSettingsFile(board.found.File)
}

func (board Board) accounts() (accounts.AccountBook, error) {
	book, err := board.store().Book()
	if err != nil {
		return book, problem.Messages{}.AccountsUnreadable(err)
	}
	return book, nil
}

func (board Board) after(err error) (Report, error) {
	if err != nil {
		return Report{}, err
	}
	return board.reloaded()
}

func (board Board) reloaded() (Report, error) {
	found, err := settings.Load(board.found.File)
	if err != nil {
		return Report{}, problem.Messages{}.SettingsNotSaved(err)
	}
	return NewBoard(found, board.list).Report()
}

func (board Board) changeDrive(id string, open bool) error {
	if !open {
		return board.file().CloseForPeople(func(path string) bool {
			return drives.DriveKey{}.Of(path) == id
		})
	}
	return board.open(id)
}

func (board Board) open(id string) error {
	path, err := board.volume(id)
	if err != nil {
		return err
	}
	groups, err := apps.NewAppStore(board.found.Folder).Book()
	if err != nil {
		return err
	}
	err = board.free(groups.GroupOn(path))
	if err != nil {
		return err
	}
	return board.withVaults(path)
}

func (board Board) volume(id string) (string, error) {
	paths := board.list.MountPaths()
	index := slices.IndexFunc(paths, func(path string) bool {
		return drives.DriveKey{}.Of(path) == id
	})
	if index < 0 {
		return "", problem.Messages{}.NoSuchDrive()
	}
	return paths[index], nil
}

func (Board) free(group string) error {
	if group != "" {
		return problem.Messages{}.UsedByApps(group)
	}
	return nil
}

func (board Board) withVaults(path string) error {
	if err := (accounts.VaultFolder{}).MakeOnDrive(path); err != nil {
		return problem.Messages{}.VaultsFolderNotMade(err)
	}
	return board.file().OpenForPeople(path)
}

func (board Board) nameOf(id string) (string, error) {
	book, err := board.accounts()
	if err != nil {
		return "", err
	}
	return board.named(book, id)
}

func (Board) named(book accounts.AccountBook, id string) (string, error) {
	index := slices.IndexFunc(book.Accounts, func(account accounts.Account) bool {
		return VaultKey{}.Of(account.Name) == id
	})
	if index < 0 {
		return "", problem.Messages{}.NoSuchAccount()
	}
	return book.Accounts[index].Name, nil
}

func (Board) people(book accounts.AccountBook) []PersonView {
	views := []PersonView{}
	for _, account := range book.Accounts {
		views = append(views, PersonView{Id: VaultKey{}.Of(account.Name), Name: account.Name, Admin: account.Admin})
	}
	return views
}

func (board Board) drives(found []volumes.Volume, groups apps.AppBook) []DriveView {
	return append(board.connected(found, groups), board.away(found)...)
}

func (board Board) connected(found []volumes.Volume, groups apps.AppBook) []DriveView {
	views := []DriveView{}
	for _, view := range board.catalog.AdminViews(found) {
		views = append(views, DriveView{Id: view.Id, Name: view.Name, Path: view.Path, Open: view.Shared && view.Open, Connected: true, Writable: view.Writable, Group: groups.GroupOn(view.Path)})
	}
	return views
}

func (board Board) away(found []volumes.Volume) []DriveView {
	views := []DriveView{}
	for _, path := range board.found.People.Drives {
		views = append(views, board.ifAway(path, found)...)
	}
	return views
}

func (Board) ifAway(path string, found []volumes.Volume) []DriveView {
	here := slices.ContainsFunc(found, func(volume volumes.Volume) bool {
		return volume.Path == path
	})
	if here {
		return nil
	}
	return []DriveView{{Id: drives.DriveKey{}.Of(path), Name: filepath.Base(path), Path: path, Open: true}}
}
