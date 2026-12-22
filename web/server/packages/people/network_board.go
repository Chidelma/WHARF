package people

import (
	"wharf/network"
	"wharf/problem"
	"wharf/settings"
	"wharf/visits"
)

type NetworkBoard struct {
	found settings.ServerSettings
}

func NewNetworkBoard(found settings.ServerSettings) NetworkBoard {
	return NetworkBoard{found: found}
}

func OpenNetworkBoard() (NetworkBoard, error) {
	found, err := settings.FromEnvironment()
	return NewNetworkBoard(found), err
}

func (board NetworkBoard) Report() (NetworkReport, error) {
	last := visits.NewVisitBook(board.found.Folder).Last()
	return NetworkReport{PeopleFrom: board.found.PeopleFrom, LastVisit: last}, nil
}

func (board NetworkBoard) Save(header string, proxies []string) (NetworkReport, error) {
	source, err := board.source(header, proxies)
	if err != nil {
		return NetworkReport{}, problem.Messages{}.BadSetting(err)
	}
	return board.after(board.file().SavePeopleFrom(source))
}

func (board NetworkBoard) Remove() (NetworkReport, error) {
	return board.after(board.file().RemovePeopleFrom())
}

func (NetworkBoard) source(header string, proxies []string) (settings.PeopleSource, error) {
	addresses, err := network.ParseAddressList(proxies)
	if err != nil {
		return settings.PeopleSource{}, err
	}
	source := settings.PeopleSource{Header: header, Proxies: addresses}
	return source, source.Check()
}

func (board NetworkBoard) file() settings.SettingsFile {
	return settings.NewSettingsFile(board.found.File)
}

func (board NetworkBoard) after(err error) (NetworkReport, error) {
	if err != nil {
		return NetworkReport{}, err
	}
	return board.reloaded()
}

func (board NetworkBoard) reloaded() (NetworkReport, error) {
	found, err := settings.Load(board.found.File)
	if err != nil {
		return NetworkReport{}, problem.Messages{}.SettingsNotSaved(err)
	}
	return NewNetworkBoard(found).Report()
}
