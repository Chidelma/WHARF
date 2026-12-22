package sharing

import (
	"path/filepath"
	"slices"
	"strings"

	"wharf/accounts"
	"wharf/browse"
	"wharf/containers"
	"wharf/problem"
)

type SharedItems struct {
	shares   ShareBook
	accounts accounts.AccountBook
}

func NewSharedItems(shares ShareBook, people accounts.AccountBook) SharedItems {
	return SharedItems{shares: shares, accounts: people}
}

func (SharedItems) editLevel() string {
	return "edit"
}

func (items SharedItems) List(drivePath string, driveKey string, visitor string) browse.FolderView {
	key := accounts.AccountName{}.Key(visitor)
	view := browse.FolderView{Items: []browse.ItemView{}, ReadOnly: true, Shares: map[string]browse.ShareMark{}}
	for _, share := range items.shares.SharedWith(key, driveKey) {
		items.add(&view, share, drivePath, key)
	}
	view.Items = browse.FolderReader{}.Sorted(view.Items)
	return view
}

func (items SharedItems) add(view *browse.FolderView, share Share, drivePath string, key string) {
	owner, found := items.accounts.Find(share.Place.Owner)
	listed := browse.FolderReader{}.Item(share.Label, items.target(drivePath, owner.Name, share))
	if !found || len(listed) == 0 {
		return
	}
	view.Items = append(view.Items, listed...)
	view.Shares[share.Label] = browse.ShareMark{Owner: owner.Name, Level: share.LevelFor(key), Everyone: share.ForEveryone()}
}

func (SharedItems) target(drivePath string, owner string, share Share) string {
	return filepath.Join(accounts.VaultFolder{}.Path(drivePath, owner), share.Place.Path)
}

func (items SharedItems) Folder(drivePath string, driveKey string, visitor string, path string) (browse.FolderView, error) {
	label, rest, _ := strings.Cut(path, "/")
	share, owner, err := items.find(driveKey, accounts.AccountName{}.Key(visitor), label)
	if err != nil {
		return browse.FolderView{}, err
	}
	spot := items.spotOf(drivePath, owner, share, rest)
	view, err := containers.NewFolders(browse.NewPrivateFolders(nil)).ReadBelow(spot.Root, spot.Base, spot.Rest)
	view.Path = path
	view.ReadOnly = view.ReadOnly || share.LevelFor(accounts.AccountName{}.Key(visitor)) != items.editLevel()
	return view, err
}

func (items SharedItems) Spot(drivePath string, driveKey string, visitor string, path string) (containers.Spot, error) {
	label, rest, _ := strings.Cut(path, "/")
	share, owner, err := items.find(driveKey, accounts.AccountName{}.Key(visitor), label)
	return items.spotOf(drivePath, owner, share, rest), err
}

func (SharedItems) spotOf(drivePath string, owner string, share Share, rest string) containers.Spot {
	return containers.Spot{Root: accounts.VaultFolder{}.Path(drivePath, owner), Base: share.Place.Path, Rest: rest, Label: share.Label}
}

func (items SharedItems) find(driveKey string, key string, label string) (Share, string, error) {
	shared := items.shares.SharedWith(key, driveKey)
	index := slices.IndexFunc(shared, func(share Share) bool {
		return share.Label == label
	})
	if index < 0 {
		return Share{}, "", items.notThere(label)
	}
	return items.withOwner(shared[index])
}

func (SharedItems) notThere(label string) error {
	if label == "" {
		return problem.Messages{}.OpenFirst()
	}
	return problem.Messages{}.FolderMissing()
}

func (items SharedItems) withOwner(share Share) (Share, string, error) {
	owner, found := items.accounts.Find(share.Place.Owner)
	if !found {
		return Share{}, "", problem.Messages{}.FolderMissing()
	}
	return share, owner.Name, nil
}

func (items SharedItems) Marks(driveKey string, visitor string, path string) map[string]browse.ShareMark {
	marks := map[string]browse.ShareMark{}
	for _, share := range items.shares.Inside(accounts.AccountName{}.Key(visitor), driveKey, path) {
		marks[share.LastName()] = browse.ShareMark{Level: items.editLevel(), Everyone: share.ForEveryone()}
	}
	return marks
}

func (items SharedItems) WriteSpot(drivePath string, driveKey string, visitor string, path string) (containers.Spot, error) {
	label, rest, _ := strings.Cut(path, "/")
	key := accounts.AccountName{}.Key(visitor)
	share, owner, err := items.find(driveKey, key, label)
	if err != nil {
		return containers.Spot{}, err
	}
	return items.spotOf(drivePath, owner, share, rest), items.editable(share, key)
}

func (items SharedItems) editable(share Share, key string) error {
	if share.LevelFor(key) != items.editLevel() {
		return problem.Messages{}.ViewOnly()
	}
	return nil
}
