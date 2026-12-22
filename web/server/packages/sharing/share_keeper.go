package sharing

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"wharf/accounts"
	"wharf/drives"
)

type ShareKeeper struct {
	file   ShareFile
	drives []string
}

func NewShareKeeper(folder string, peopleDrives []string) ShareKeeper {
	return ShareKeeper{file: NewShareFile(folder), drives: peopleDrives}
}

func (keeper ShareKeeper) MakeWay(from string, to string) error {
	source, known := keeper.placeOf(from)
	return keeper.makeWay(keeper.known(source, known), to)
}

func (keeper ShareKeeper) MakeWayWhenFree(from string, to string) error {
	return keeper.whenFree(from, to)
}

func (keeper ShareKeeper) Moved(from string, to string) error {
	source, sourceKnown := keeper.placeOf(from)
	target, targetKnown := keeper.placeOf(to)
	return keeper.movedTo(from, source, target, keeper.sameOwner(source, target, sourceKnown, targetKnown))
}

func (keeper ShareKeeper) NewAt(path string) error {
	top := keeper.topMissing(path)
	return keeper.goneWhenInVault(top)
}

func (keeper ShareKeeper) Gone(path string) error {
	place, known := keeper.placeOf(path)
	closed := keeper.drivesUnder(path)
	return keeper.file.Change(func(changes ShareChanges) {
		keeper.forget(changes, place, known, closed)
	})
}

func (keeper ShareKeeper) makeWay(from *SharePlace, to string) error {
	target, known := keeper.placeOf(to)
	closed := keeper.drivesUnder(to)
	return keeper.file.Change(func(changes ShareChanges) {
		keeper.clearWay(changes, from, target, known, closed)
	})
}

func (keeper ShareKeeper) whenFree(from string, to string) error {
	if !keeper.missing(to) {
		return nil
	}
	return keeper.MakeWay(from, to)
}

func (ShareKeeper) sameOwner(source SharePlace, target SharePlace, sourceKnown bool, targetKnown bool) bool {
	return sourceKnown && targetKnown && source.Owner == target.Owner
}

func (ShareKeeper) known(place SharePlace, known bool) *SharePlace {
	if !known {
		return nil
	}
	return &place
}

func (keeper ShareKeeper) clearWay(changes ShareChanges, from *SharePlace, target SharePlace, known bool, closed []string) {
	if known {
		changes.MakeWay(from, target)
	}
	keeper.close(changes, closed)
}

func (keeper ShareKeeper) forget(changes ShareChanges, place SharePlace, known bool, closed []string) {
	if known {
		changes.Gone(place)
	}
	keeper.close(changes, closed)
}

func (ShareKeeper) close(changes ShareChanges, closed []string) {
	for _, drive := range closed {
		changes.CloseDrive(drive)
	}
}

func (keeper ShareKeeper) movedTo(from string, source SharePlace, target SharePlace, sameOwner bool) error {
	if !sameOwner {
		return keeper.Gone(from)
	}
	return keeper.file.Change(func(changes ShareChanges) {
		changes.Moved(source, target)
	})
}

func (ShareKeeper) missing(path string) bool {
	_, err := os.Lstat(path)
	return errors.Is(err, fs.ErrNotExist)
}

func (keeper ShareKeeper) topMissing(path string) string {
	top := ""
	for folder := path; keeper.missing(folder) && folder != filepath.Dir(folder); folder = filepath.Dir(folder) {
		top = folder
	}
	return top
}

func (keeper ShareKeeper) goneWhenInVault(top string) error {
	place, known := keeper.placeOf(top)
	if top == "" || !known || place.Path == "" {
		return nil
	}
	return keeper.Gone(top)
}

func (keeper ShareKeeper) drivesUnder(path string) []string {
	found := []string{}
	for _, root := range keeper.drives {
		found = append(found, keeper.ifUnder(root, path)...)
	}
	return found
}

func (ShareKeeper) ifUnder(root string, path string) []string {
	vaults := accounts.VaultFolder{}.OnDrive(root)
	if vaults != path && !strings.HasPrefix(vaults, path+string(filepath.Separator)) {
		return []string{}
	}
	return []string{drives.DriveKey{}.Of(root)}
}

func (keeper ShareKeeper) placeOf(path string) (SharePlace, bool) {
	for _, root := range keeper.drives {
		place, found := keeper.placeOn(root, path)
		if found {
			return place, true
		}
	}
	return SharePlace{}, false
}

func (ShareKeeper) placeOn(root string, path string) (SharePlace, bool) {
	inside, found := strings.CutPrefix(path, accounts.VaultFolder{}.OnDrive(root)+string(filepath.Separator))
	owner, rest, _ := strings.Cut(inside, string(filepath.Separator))
	return NewSharePlace(owner, drives.DriveKey{}.Of(root), filepath.ToSlash(rest)), found && owner != ""
}
