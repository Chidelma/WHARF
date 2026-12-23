package s3

import (
	"io/fs"
	"net/http"
	"os"
	"slices"
	"time"

	"wharf/apps"
	"wharf/caller"
	"wharf/drives"
	"wharf/settings"
	"wharf/volumes"
)

type Gate struct {
	settings string
	catalog  drives.Catalog
	store    apps.AppStore
	refusals apps.RefusalBook
	finder   caller.Finder
	now      func() time.Time
}

func (Gate) folderMode() fs.FileMode {
	return 0o755
}

func NewGate(found settings.ServerSettings, list volumes.VolumeList, now func() time.Time) Gate {
	return Gate{
		settings: found.Folder,
		catalog:  drives.NewCatalog(found, drives.NewMountCheck(list.MountPaths())),
		store:    apps.NewAppStore(found.Folder),
		refusals: apps.NewRefusalBook(found.Folder),
		finder:   caller.NewFinder(found),
		now:      now,
	}
}

func (gate Gate) Open(request *http.Request) (Visit, error) {
	signed, pass, err := gate.admit(request)
	if err != nil {
		return Visit{}, err
	}
	place, err := gate.place(pass)
	return Visit{Place: place, Proof: signed.Proof(pass.SecretKey)}, err
}

func (gate Gate) Signer(request *http.Request) (apps.Pass, error) {
	_, pass, err := gate.admit(request)
	return pass, err
}

func (gate Gate) admit(request *http.Request) (SignedRequest, apps.Pass, error) {
	signed, err := ReadSignedRequest(request)
	if err != nil {
		return SignedRequest{}, apps.Pass{}, err
	}
	pass, err := gate.pass(signed.AccessKey())
	if err != nil {
		return SignedRequest{}, apps.Pass{}, err
	}
	err = signed.Check(pass.SecretKey, gate.now())
	if err != nil {
		return SignedRequest{}, apps.Pass{}, err
	}
	err = gate.checkAddress(pass.App, request)
	if err != nil {
		return SignedRequest{}, apps.Pass{}, err
	}
	return signed, pass, nil
}

func (gate Gate) pass(accessKey string) (apps.Pass, error) {
	book, err := gate.store.Book()
	if err != nil {
		return apps.Pass{}, err
	}
	pass, found := book.Pass(accessKey)
	return pass, gate.known(found)
}

func (Gate) known(found bool) error {
	if !found {
		return Faults{}.UnknownKey()
	}
	return nil
}

func (gate Gate) checkAddress(app apps.App, request *http.Request) error {
	address := gate.finder.ProxyAddress(request)
	switch {
	case app.Admits(address):
		return nil
	case !address.IsValid():
		return Faults{}.AddressRefused(app.Name, "of this request")
	}
	gate.refusals.Note(app.Name, apps.Refusal{Address: address.String(), At: uint64(gate.now().Unix())})
	return Faults{}.AddressRefused(app.Name, address.String())
}

func (gate Gate) place(pass apps.Pass) (Place, error) {
	drive, err := gate.drive(pass.App.Drive)
	if err != nil {
		return Place{}, err
	}
	folder := apps.AppFolder{}.Of(drive.Path, pass.App.Name)
	err = gate.makeMissing(folder, drive.Writable())
	return gate.described(pass, folder, drive), err
}

func (gate Gate) described(pass apps.Pass, folder string, drive settings.SharedDrive) Place {
	return Place{
		Bucket: pass.App.Name, Folder: folder, Limit: pass.Limit, Writable: drive.Writable(),
		FileBytes: pass.App.FileBytes, SpaceBytes: pass.App.SpaceBytes, Settings: gate.settings,
	}
}

func (gate Gate) drive(path string) (settings.SharedDrive, error) {
	connected := gate.catalog.Connected()
	index := slices.IndexFunc(connected, func(drive settings.SharedDrive) bool {
		return drive.Path == path
	})
	if index < 0 {
		return settings.SharedDrive{}, Faults{}.DriveAway()
	}
	return connected[index], nil
}

func (gate Gate) makeMissing(folder string, writable bool) error {
	info, err := os.Stat(folder)
	if writable && (err != nil || !info.IsDir()) {
		return os.MkdirAll(folder, gate.folderMode())
	}
	return nil
}
