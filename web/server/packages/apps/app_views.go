package apps

import (
	"net"
	"net/netip"
	"path/filepath"
	"slices"
	"strconv"

	"wharf/drives"
	"wharf/settings"
)

type AppViews struct {
	found     settings.ServerSettings
	connected []settings.SharedDrive
	catalog   drives.Catalog
	refusals  RefusalBook
}

func NewAppViews(found settings.ServerSettings, catalog drives.Catalog) AppViews {
	return AppViews{found: found, connected: catalog.Connected(), catalog: catalog, refusals: NewRefusalBook(found.Folder)}
}

func (AppViews) usualListen() netip.AddrPort {
	return netip.MustParseAddrPort("127.0.0.1:9000")
}

func (AppViews) anyName() string {
	return "name-of-this-server"
}

func (AppViews) scheme() string {
	return "http://"
}

func (views AppViews) Report(book AppBook) AppReport {
	listen := views.listen()
	return AppReport{
		Address: views.scheme() + views.hostOf(listen),
		Port:    int(listen.Port()),
		Drives:  views.offered(),
		Apps:    views.all(book),
	}
}

func (views AppViews) listen() netip.AddrPort {
	listen, err := netip.ParseAddrPort(views.found.S3Listen)
	if err != nil {
		return views.usualListen()
	}
	return listen
}

func (views AppViews) hostOf(listen netip.AddrPort) string {
	if listen.Addr().IsUnspecified() {
		return net.JoinHostPort(views.anyName(), strconv.Itoa(int(listen.Port())))
	}
	return listen.String()
}

func (views AppViews) offered() []AppDrive {
	found := []AppDrive{}
	for _, drive := range views.connected {
		found = append(found, views.offer(drive)...)
	}
	return found
}

func (views AppViews) offer(drive settings.SharedDrive) []AppDrive {
	if !drive.Writable() || slices.Contains(views.found.People.Drives, drive.Path) {
		return []AppDrive{}
	}
	return []AppDrive{{Id: views.catalog.IdOf(drive.Path), Name: filepath.Base(drive.Path)}}
}

func (views AppViews) all(book AppBook) []AppView {
	found := []AppView{}
	for _, app := range book.Apps {
		found = append(found, views.viewOf(app))
	}
	return found
}

func (views AppViews) viewOf(app App) AppView {
	connected := views.connectedAt(app.Drive)
	return AppView{
		Name: app.Name, Drive: drives.DriveKey{}.Of(app.Drive), DriveName: filepath.Base(app.Drive),
		Connected: len(connected) > 0, Writable: slices.ContainsFunc(connected, settings.SharedDrive.Writable),
		AccessKey: app.AccessKey, Allow: app.Allow, FileBytes: app.FileBytes, SpaceBytes: app.SpaceBytes,
		Refused: views.refusalOf(app),
		Keys:    views.keysOf(app.Keys),
	}
}

func (views AppViews) refusalOf(app App) *Refusal {
	last := views.refusals.Last(app.Name)
	if last == nil {
		return nil
	}
	return views.stillRefused(app, last)
}

func (AppViews) stillRefused(app App, last *Refusal) *Refusal {
	address, _ := netip.ParseAddr(last.Address)
	if app.Admits(address) {
		return nil
	}
	return last
}

func (views AppViews) connectedAt(path string) []settings.SharedDrive {
	index := slices.IndexFunc(views.connected, func(drive settings.SharedDrive) bool {
		return drive.Path == path
	})
	if index < 0 {
		return []settings.SharedDrive{}
	}
	return views.connected[index : index+1]
}

func (AppViews) keysOf(keys []LimitedKey) []KeyView {
	found := []KeyView{}
	for _, key := range keys {
		found = append(found, KeyView{Name: key.Name, AccessKey: key.AccessKey, Prefix: key.Prefix, ReadOnly: key.ReadOnly})
	}
	return found
}
