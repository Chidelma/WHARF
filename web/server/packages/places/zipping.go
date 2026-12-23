package places

import (
	"net/http"
	"strings"

	"wharf/browse"
	"wharf/containers"
	"wharf/zips"
)

type Zipping struct {
	places Places
}

func (places Places) Zipping() Zipping {
	return Zipping{places: places}
}

func (zipping Zipping) Folder(visitor Visitor, id string, path string) (*http.Response, error) {
	spot, err := zipping.places.Spots().Find(visitor, id, path)
	if err != nil {
		return nil, err
	}
	return containers.Downloads{}.Zip(spot, zipping.private(id, spot.Root), path)
}

func (zipping Zipping) Many(visitor Visitor, id string, folder string, names string) (*http.Response, error) {
	chosen, err := zips.ChosenNames{}.Parse(names)
	if err != nil {
		return nil, err
	}
	items, err := zipping.items(visitor, id, folder, chosen)
	if err != nil {
		return nil, err
	}
	return zips.ZipAnswer{}.Of(folder, func(entries zips.ZipEntry) error {
		return zips.NewDriveZip(entries).Items(items)
	}), nil
}

func (zipping Zipping) items(visitor Visitor, id string, folder string, names []string) ([]zips.ZipItem, error) {
	items := []zips.ZipItem{}
	for _, name := range names {
		item, err := zipping.item(visitor, id, folder, name)
		if err != nil {
			return nil, err
		}
		items = append(items, item)
	}
	return items, nil
}

func (zipping Zipping) item(visitor Visitor, id string, folder string, name string) (zips.ZipItem, error) {
	spot, err := zipping.places.Spots().Find(visitor, id, zipping.joined(folder, name))
	if err != nil {
		return zips.ZipItem{}, err
	}
	return containers.Downloads{}.Item(spot, name, zipping.private(id, spot.Root))
}

func (Zipping) joined(folder string, name string) string {
	return strings.TrimPrefix(folder+"/"+name, "/")
}

func (zipping Zipping) private(id string, root string) browse.PrivateFolders {
	switch {
	case zipping.places.Computer().Owns(id):
		return zipping.places.Computer().Private(root)
	case zipping.ofAPerson(id):
		return browse.NewPrivateFolders(nil)
	}
	return browse.NewPrivateFolders(zipping.places.catalog.VaultFolders())
}

func (zipping Zipping) ofAPerson(id string) bool {
	return strings.HasPrefix(id, zipping.places.minePrefix()) || strings.HasPrefix(id, zipping.places.sharedPrefix())
}
