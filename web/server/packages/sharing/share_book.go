package sharing

import (
	"path/filepath"

	"wharf/accounts"
)

type ShareBook struct {
	Shares []Share `json:"shares"`
}

func (ShareBook) fileName() string {
	return "shares.json"
}

func (ShareBook) Load(folder string) (ShareBook, error) {
	book := ShareBook{Shares: []Share{}}
	return book, accounts.NewPrivateFile(filepath.Join(folder, book.fileName())).Read(&book)
}

func (book ShareBook) SharedWith(key string, drive string) []Share {
	found := []Share{}
	for _, share := range book.Shares {
		found = append(found, book.ifSharedWith(share, key, drive)...)
	}
	return found
}

func (ShareBook) ifSharedWith(share Share, key string, drive string) []Share {
	if share.Place.Drive != drive || share.Place.Owner == key || share.LevelFor(key) == "" {
		return []Share{}
	}
	return []Share{share}
}

func (book ShareBook) Inside(owner string, drive string, folder string) []Share {
	found := []Share{}
	for _, share := range book.Shares {
		found = append(found, book.ifInside(share, SharePlace{Owner: owner, Drive: drive, Path: folder})...)
	}
	return found
}

func (ShareBook) ifInside(share Share, place SharePlace) []Share {
	if share.Place.Owner != place.Owner || share.Place.Drive != place.Drive || share.Parent() != place.Path {
		return []Share{}
	}
	return []Share{share}
}
