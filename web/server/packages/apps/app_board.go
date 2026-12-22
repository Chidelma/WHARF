package apps

import (
	"slices"

	"wharf/amounts"
	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
	"wharf/volumes"
)

type AppBoard struct {
	found   settings.ServerSettings
	catalog drives.Catalog
	store   AppStore
}

func NewAppBoard(found settings.ServerSettings, list volumes.VolumeList) AppBoard {
	catalog := drives.NewCatalog(found, drives.NewMountCheck(list.MountPaths()))
	return AppBoard{found: found, catalog: catalog, store: NewAppStore(found.Folder)}
}

func OpenAppBoard() (AppBoard, error) {
	found, err := settings.FromEnvironment()
	return NewAppBoard(found, volumes.SystemVolumes()), err
}

func (board AppBoard) Report() (AppReport, error) {
	book, err := board.store.Book()
	return NewAppViews(board.found, board.catalog).Report(book), err
}

func (board AppBoard) Add(name string, drive string, allow []string) (AppKeyView, error) {
	path, err := board.appDrive(drive)
	if err != nil {
		return AppKeyView{}, err
	}
	ranges, err := AddressText{}.Normalize(allow)
	if err != nil {
		return AppKeyView{}, err
	}
	checked, err := AppName{}.Check(name)
	if err != nil {
		return AppKeyView{}, err
	}
	app := App{Name: checked, Drive: path, AccessKey: AppKey{}.Access(), SecretKey: AppKey{}.Secret(), Allow: ranges}
	err = board.store.Change(func(book *AppBook) error {
		return board.insert(book, app)
	})
	return AppKeyView{Name: app.Name, AccessKey: app.AccessKey, SecretKey: app.SecretKey}, err
}

func (board AppBoard) RenewKey(name string) (AppKeyView, error) {
	access, secret := AppKey{}.Access(), AppKey{}.Secret()
	err := board.changeApp(name, func(app *App) {
		app.AccessKey, app.SecretKey = access, secret
	})
	return AppKeyView{Name: name, AccessKey: access, SecretKey: secret}, err
}

func (board AppBoard) AddKey(name string, keyName string, limit KeyLimit) (AppKeyView, error) {
	err := limit.Check()
	if err != nil {
		return AppKeyView{}, err
	}
	checked, err := AppName{}.Check(keyName)
	if err != nil {
		return AppKeyView{}, err
	}
	key := LimitedKey{Name: checked, AccessKey: AppKey{}.Access(), SecretKey: AppKey{}.Secret(), KeyLimit: limit}
	err = board.store.Change(func(book *AppBook) error {
		return board.insertKey(book, name, key)
	})
	return AppKeyView{Name: name, AccessKey: key.AccessKey, SecretKey: key.SecretKey, KeyName: key.Name, Prefix: key.Prefix, ReadOnly: key.ReadOnly}, err
}

func (board AppBoard) RemoveKey(name string, keyName string) (AppReport, error) {
	err := board.store.Change(func(book *AppBook) error {
		return board.dropKey(book, name, keyName)
	})
	return board.reportAfter(err)
}

func (board AppBoard) SetLimits(name string, fileBytes *int64, spaceBytes *int64) (AppReport, error) {
	file, err := amounts.ByteCount{}.Optional(fileBytes)
	if err != nil {
		return AppReport{}, err
	}
	space, err := amounts.ByteCount{}.Optional(spaceBytes)
	if err != nil {
		return AppReport{}, err
	}
	err = board.changeApp(name, func(app *App) {
		app.FileBytes, app.SpaceBytes = file, space
	})
	return board.reportAfter(err)
}

func (board AppBoard) SetAllow(name string, allow []string) (AppReport, error) {
	ranges, err := AddressText{}.Normalize(allow)
	if err != nil {
		return AppReport{}, err
	}
	err = board.changeApp(name, func(app *App) {
		app.Allow = ranges
	})
	return board.reportAfter(err)
}

func (board AppBoard) Remove(name string) (AppReport, error) {
	err := board.store.Change(func(book *AppBook) error {
		return board.drop(book, name)
	})
	if err != nil {
		return AppReport{}, err
	}
	NewRefusalBook(board.found.Folder).Forget(name)
	return board.Report()
}

func (board AppBoard) appDrive(id string) (string, error) {
	drive, err := board.catalog.SharedDrive(id)
	if err != nil {
		return "", err
	}
	err = board.writableCheck(drive)
	if err != nil {
		return "", err
	}
	return drive.Path, board.forAppsCheck(drive.Path)
}

func (AppBoard) writableCheck(drive settings.SharedDrive) error {
	if !drive.Writable() {
		return problem.Messages{}.ReadOnly()
	}
	return nil
}

func (board AppBoard) forAppsCheck(path string) error {
	if slices.Contains(board.found.People.Drives, path) {
		return problem.Messages{}.OpenForPeople()
	}
	return nil
}

func (AppBoard) insert(book *AppBook, app App) error {
	err := book.Free(app.Name)
	if err != nil {
		return err
	}
	err = AppFolder{}.MakeNew(app.Drive, app.Name)
	if err != nil {
		return err
	}
	book.Apps = append(book.Apps, app)
	return nil
}

func (board AppBoard) insertKey(book *AppBook, name string, key LimitedKey) error {
	index, err := book.Index(name)
	if err != nil {
		return err
	}
	app := &book.Apps[index]
	err = board.keyFreeCheck(*app, key.Name)
	if err != nil {
		return err
	}
	app.Keys = append(app.Keys, key)
	return nil
}

func (board AppBoard) keyFreeCheck(app App, keyName string) error {
	if app.Name == keyName || board.keyIndex(app, keyName) >= 0 {
		return problem.Messages{}.NameTaken()
	}
	return nil
}

func (AppBoard) keyIndex(app App, keyName string) int {
	return slices.IndexFunc(app.Keys, func(key LimitedKey) bool {
		return key.Name == keyName
	})
}

func (board AppBoard) dropKey(book *AppBook, name string, keyName string) error {
	index, err := book.Index(name)
	if err != nil {
		return err
	}
	app := &book.Apps[index]
	at := board.keyIndex(*app, keyName)
	if at < 0 {
		return problem.Messages{}.NoSuchKey()
	}
	app.Keys = slices.Delete(app.Keys, at, at+1)
	return nil
}

func (AppBoard) drop(book *AppBook, name string) error {
	index, err := book.Index(name)
	if err != nil {
		return err
	}
	book.Apps = slices.Delete(book.Apps, index, index+1)
	return nil
}

func (board AppBoard) changeApp(name string, work func(*App)) error {
	return board.store.Change(func(book *AppBook) error {
		index, err := book.Index(name)
		if err != nil {
			return err
		}
		work(&book.Apps[index])
		return nil
	})
}

func (board AppBoard) reportAfter(err error) (AppReport, error) {
	if err != nil {
		return AppReport{}, err
	}
	return board.Report()
}
