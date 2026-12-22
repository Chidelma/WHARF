package places

import (
	"errors"
	"path/filepath"
	"slices"

	"wharf/changes"
	"wharf/containers"
	"wharf/problem"
)

type Edits struct {
	writes Writes
}

func (places Places) Edits() Edits {
	return Edits{writes: places.Writes()}
}

func (edits Edits) NewFolder(visitor Visitor, id string, path string, name string) ([]string, error) {
	spot, err := edits.writes.Write(visitor, id, path)
	if err != nil {
		return nil, err
	}
	err = changes.ItemName{}.Check(name)
	if err != nil {
		return nil, err
	}
	err = edits.writes.Keeper().NewAt(filepath.Join(spot.Full(), name))
	if err != nil {
		return nil, err
	}
	made, err := changes.FileChanges{}.NewFolder(spot.Root, spot.Path(), name)
	edits.writes.Noted(spot.Root)
	return []string{spot.Shown(made)}, err
}

func (edits Edits) Rename(visitor Visitor, id string, path string, name string) ([]string, error) {
	spot, err := edits.writes.Change(visitor, id, path)
	if err != nil {
		return nil, err
	}
	err = changes.ItemName{}.Check(name)
	if err != nil {
		return nil, err
	}
	keeper := edits.writes.Keeper()
	target := filepath.Join(filepath.Dir(spot.Full()), name)
	err = keeper.MakeWayWhenFree(spot.Full(), target)
	if err != nil {
		return nil, err
	}
	renamed, err := changes.FileChanges{}.Rename(spot.Root, spot.Path(), name)
	edits.writes.Noted(spot.Root)
	if err != nil {
		return nil, err
	}
	return []string{spot.Shown(renamed)}, keeper.Moved(spot.Full(), target)
}

func (edits Edits) Trash(visitor Visitor, id string, paths []string) ([]string, error) {
	spots, err := edits.spotsOf(visitor, id, paths)
	if err != nil {
		return nil, err
	}
	root, err := edits.oneRoot(spots)
	if err != nil {
		return nil, err
	}
	gone, err := changes.FileChanges{}.Trash(root, edits.pathsOf(spots), edits.writes.Keeper().Gone)
	edits.writes.Noted(root)
	return edits.shownAll(spots, gone), err
}

func (edits Edits) TrashList(visitor Visitor, id string) ([]changes.TrashRecord, error) {
	spot, err := edits.writes.Own(visitor, id)
	if err != nil {
		return nil, err
	}
	return changes.FileChanges{}.TrashList(spot.Root)
}

func (edits Edits) EmptyTrash(visitor Visitor, id string) error {
	spot, err := edits.writes.Own(visitor, id)
	if err != nil {
		return err
	}
	err = edits.vaultOnly(id)
	if err != nil {
		return err
	}
	return changes.FileChanges{}.EmptyTrash(spot.Root)
}

func (edits Edits) Restore(visitor Visitor, id string, ids []string) ([]string, error) {
	spot, err := edits.writes.Own(visitor, id)
	if err != nil {
		return nil, err
	}
	keeper := edits.writes.Keeper()
	records, listErr := changes.FileChanges{}.TrashList(spot.Root)
	err = errors.Join(listErr, edits.each(edits.chosenPaths(spot.Root, records, ids), keeper.NewAt))
	if err != nil {
		return nil, err
	}
	restored, err := changes.FileChanges{}.Restore(spot.Root, ids)
	edits.writes.Noted(spot.Root)
	if err != nil {
		return nil, err
	}
	return restored, edits.each(edits.under(spot.Root, restored), keeper.Gone)
}

func (edits Edits) vaultOnly(id string) error {
	if !edits.writes.IsVault(id) {
		return problem.Messages{}.WholeDrive()
	}
	return nil
}

func (edits Edits) spotsOf(visitor Visitor, id string, paths []string) ([]containers.Spot, error) {
	spots := []containers.Spot{}
	for _, path := range paths {
		spot, err := edits.writes.Change(visitor, id, path)
		if err != nil {
			return nil, err
		}
		spots = append(spots, spot)
	}
	return spots, nil
}

func (edits Edits) oneRoot(spots []containers.Spot) (string, error) {
	if len(spots) == 0 || edits.mixed(spots) {
		return "", problem.Messages{}.BadPath()
	}
	return spots[0].Root, nil
}

func (Edits) mixed(spots []containers.Spot) bool {
	for _, spot := range spots {
		if spot.Root != spots[0].Root {
			return true
		}
	}
	return false
}

func (Edits) pathsOf(spots []containers.Spot) []string {
	paths := []string{}
	for _, spot := range spots {
		paths = append(paths, spot.Path())
	}
	return paths
}

func (Edits) shownAll(spots []containers.Spot, gone []string) []string {
	shown := []string{}
	for index, path := range gone {
		shown = append(shown, spots[index].Shown(path))
	}
	return shown
}

func (edits Edits) chosenPaths(root string, records []changes.TrashRecord, ids []string) []string {
	paths := []string{}
	for _, record := range records {
		paths = append(paths, edits.ifChosen(root, record, ids)...)
	}
	return paths
}

func (Edits) ifChosen(root string, record changes.TrashRecord, ids []string) []string {
	if !slices.Contains(ids, record.Id) {
		return []string{}
	}
	return []string{filepath.Join(root, record.Path)}
}

func (Edits) under(root string, paths []string) []string {
	full := []string{}
	for _, path := range paths {
		full = append(full, filepath.Join(root, path))
	}
	return full
}

func (Edits) each(paths []string, step func(string) error) error {
	for _, path := range paths {
		err := step(path)
		if err != nil {
			return err
		}
	}
	return nil
}
