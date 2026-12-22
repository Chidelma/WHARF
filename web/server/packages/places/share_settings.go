package places

import (
	"strings"

	"wharf/accounts"
	"wharf/changes"
	"wharf/containers"
	"wharf/problem"
	"wharf/sharing"
)

type ShareSettings struct {
	places  Places
	failure error
}

func (places Places) ShareSettings() ShareSettings {
	return ShareSettings{places: places}
}

func OpenShareSettings() ShareSettings {
	found, err := FromEnvironment()
	return ShareSettings{places: found, failure: err}
}

func (settings ShareSettings) Look(visitor Visitor, id string, paths []string) (sharing.SharingView, error) {
	chosen, _, err := settings.placesOf(visitor, id, paths)
	if err != nil {
		return sharing.SharingView{}, err
	}
	return settings.viewOf(chosen)
}

func (settings ShareSettings) SaveMany(visitor Visitor, id string, paths []string, choice sharing.ShareChoice) (sharing.SharingView, error) {
	err := choice.CheckLevels()
	if err != nil {
		return sharing.SharingView{}, err
	}
	chosen, root, err := settings.placesOf(visitor, id, paths)
	if err != nil {
		return sharing.SharingView{}, err
	}
	err = changes.FileChanges{}.Present(root, settings.pathsOf(chosen))
	if err != nil {
		return sharing.SharingView{}, err
	}
	people, err := settings.people()
	if err != nil {
		return sharing.SharingView{}, err
	}
	keys, err := choice.Keys(people)
	if err != nil {
		return sharing.SharingView{}, err
	}
	err = sharing.NewShareFile(settings.places.folder).Change(func(book sharing.ShareChanges) {
		book.SetAll(chosen, choice.Everyone, keys)
	})
	if err != nil {
		return sharing.SharingView{}, err
	}
	return settings.viewOf(chosen)
}

func (settings ShareSettings) placesOf(visitor Visitor, id string, paths []string) ([]sharing.SharePlace, string, error) {
	checked, err := settings.checked(paths)
	if err != nil {
		return nil, "", err
	}
	root := ""
	chosen, err := settings.each(checked, func(path string) (sharing.SharePlace, error) {
		place, spot, err := settings.placeOf(visitor, id, path)
		root = spot.Root
		return place, err
	})
	return chosen, root, err
}

func (settings ShareSettings) checked(paths []string) ([]string, error) {
	if settings.failure != nil {
		return nil, settings.failure
	}
	return sharing.SharingPaths{}.Check(paths)
}

func (ShareSettings) each(paths []string, step func(string) (sharing.SharePlace, error)) ([]sharing.SharePlace, error) {
	chosen := []sharing.SharePlace{}
	for _, path := range paths {
		place, err := step(path)
		if err != nil {
			return nil, err
		}
		chosen = append(chosen, place)
	}
	return chosen, nil
}

func (settings ShareSettings) placeOf(visitor Visitor, id string, path string) (sharing.SharePlace, containers.Spot, error) {
	writes := settings.places.Writes()
	if !writes.IsVault(id) {
		return sharing.SharePlace{}, containers.Spot{}, problem.Messages{}.AdminOnly()
	}
	spot, err := writes.Write(visitor, id, path)
	key := strings.TrimPrefix(id, settings.places.minePrefix())
	return sharing.NewSharePlace(visitor.Name, key, path), spot, err
}

func (ShareSettings) pathsOf(chosen []sharing.SharePlace) []string {
	paths := []string{}
	for _, place := range chosen {
		paths = append(paths, place.Path)
	}
	return paths
}

func (settings ShareSettings) people() (accounts.AccountBook, error) {
	people, err := accounts.NewAccountStore(settings.places.folder).Book()
	return people, settings.places.unreadable(err)
}

func (settings ShareSettings) viewOf(chosen []sharing.SharePlace) (sharing.SharingView, error) {
	people, err := settings.people()
	if err != nil {
		return sharing.SharingView{}, err
	}
	shares, err := sharing.ShareBook{}.Load(settings.places.folder)
	return sharing.NewSharingViews(shares, people).Of(chosen), settings.places.unreadable(err)
}
