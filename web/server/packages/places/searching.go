package places

import (
	"net/http"
	"net/url"
	"strings"

	"wharf/browse"
	"wharf/containers"
	"wharf/drives"
	"wharf/search"
)

type Searching struct {
	places Places
}

func (places Places) Searching() Searching {
	return Searching{places: places}
}

func (searching Searching) Search(visitor Visitor, id string, values url.Values) (*http.Response, error) {
	query, err := search.QueryReader{}.From(values)
	if err != nil {
		return nil, err
	}
	start, err := searching.start(visitor, id, query.Path)
	if err != nil {
		return nil, err
	}
	return search.Stream{}.Answer(query, start), nil
}

func (searching Searching) Recent(visitor Visitor, key string) ([]search.RecentFile, error) {
	mine, err := searching.recentPlace(visitor, searching.places.minePrefix()+key, "My files")
	if err != nil {
		return nil, err
	}
	shared, err := searching.recentPlace(visitor, searching.places.sharedPrefix()+key, "Shared")
	if err != nil {
		return nil, err
	}
	return search.NewRecentWalk().Newest([]search.RecentPlace{mine, shared}), nil
}

func (searching Searching) recentPlace(visitor Visitor, id string, title string) (search.RecentPlace, error) {
	start, err := searching.start(visitor, id, "")
	return search.RecentPlace{Drive: id, Title: title, Start: start}, err
}

func (searching Searching) start(visitor Visitor, id string, path string) (search.Start, error) {
	if searching.listsShares(id, path) {
		return searching.shares(visitor, strings.TrimPrefix(id, searching.places.sharedPrefix()))
	}
	return searching.folder(visitor, id, path)
}

func (searching Searching) listsShares(id string, path string) bool {
	return path == "" && strings.HasPrefix(id, searching.places.sharedPrefix())
}

func (searching Searching) shares(visitor Visitor, key string) (search.Start, error) {
	drive, err := searching.places.personDrive(visitor, key)
	if err != nil {
		return search.Start{}, err
	}
	shared, err := searching.places.sharedItems()
	start := search.Start{Private: browse.NewPrivateFolders(nil)}
	for _, found := range shared.Found(drive.Path, drives.DriveKey{}.Of(drive.Path), visitor.Name) {
		searching.add(&start, found.Path, found.Item)
	}
	return start, searching.places.unreadable(err)
}

func (Searching) add(start *search.Start, path string, item browse.ItemView) {
	if item.Kind == "folder" {
		start.Folders = append(start.Folders, search.StartFolder{Real: path, Shown: item.Name})
		return
	}
	start.Files = append(start.Files, item)
}

func (searching Searching) folder(visitor Visitor, id string, path string) (search.Start, error) {
	spot, err := searching.places.Spots().Find(visitor, id, path)
	if err != nil {
		return search.Start{}, err
	}
	real, err := searching.realFolder(spot)
	folders := []search.StartFolder{{Real: real, Shown: path}}
	return search.Start{Folders: folders, Private: searching.places.Zipping().private(id, spot.Root)}, err
}

func (Searching) realFolder(spot containers.Spot) (string, error) {
	real, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealFolder(spot.Root, spot.Path())
	if err != nil {
		return "", err
	}
	return real, containers.ShareLimit{}.Check(spot.Root, spot.Base, real)
}
