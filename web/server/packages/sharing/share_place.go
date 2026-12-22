package sharing

import (
	"path"
	"strings"

	"wharf/accounts"
)

type SharePlace struct {
	Owner string `json:"owner"`
	Drive string `json:"drive"`
	Path  string `json:"path"`
}

func NewSharePlace(owner string, drive string, path string) SharePlace {
	return SharePlace{Owner: accounts.AccountName{}.Key(owner), Drive: drive, Path: path}
}

func (place SharePlace) Name() string {
	return path.Base("/" + place.Path)
}

func (place SharePlace) Holds(other SharePlace) bool {
	_, inside := place.rest(place.Path, other.Path)
	return place.sameVault(other) && inside
}

func (place SharePlace) MayHold(other SharePlace) bool {
	_, inside := place.rest(place.plain(place.Path), place.plain(other.Path))
	return place.sameVault(other) && inside
}

func (place SharePlace) Moved(from SharePlace, to SharePlace) (SharePlace, bool) {
	rest, inside := place.rest(from.Path, place.Path)
	moved := SharePlace{Owner: to.Owner, Drive: to.Drive, Path: to.Path + rest}
	return moved, inside && place.sameVault(from)
}

func (place SharePlace) sameVault(other SharePlace) bool {
	return place.Owner == other.Owner && place.Drive == other.Drive
}

func (SharePlace) plain(text string) string {
	return strings.ToLower(strings.ToUpper(text))
}

func (SharePlace) rest(folder string, inner string) (string, bool) {
	rest, found := strings.CutPrefix(inner, folder)
	return rest, found && (folder == "" || rest == "" || strings.HasPrefix(rest, "/"))
}
