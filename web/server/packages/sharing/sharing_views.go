package sharing

import (
	"slices"

	"wharf/accounts"
)

type SharingViews struct {
	shares ShareBook
	people accounts.AccountBook
}

func NewSharingViews(shares ShareBook, people accounts.AccountBook) SharingViews {
	return SharingViews{shares: shares, people: people}
}

func (views SharingViews) Of(chosen []SharePlace) SharingView {
	first := views.settingsOf(chosen[0])
	mixed := slices.ContainsFunc(chosen, views.differsFrom(first))
	shown := views.shown(first, mixed)
	return SharingView{Everyone: shown.Everyone, People: shown.People, Names: views.namesFor(chosen[0]), Mixed: mixed}
}

func (views SharingViews) settingsOf(place SharePlace) ShareChoice {
	share, found := views.shares.At(place)
	if !found {
		return ShareChoice{People: map[string]string{}}
	}
	return ShareChoice{Everyone: share.Everyone, People: views.named(share)}
}

func (views SharingViews) differsFrom(first ShareChoice) func(SharePlace) bool {
	return func(place SharePlace) bool {
		return !first.Same(views.settingsOf(place))
	}
}

func (SharingViews) shown(first ShareChoice, mixed bool) ShareChoice {
	if mixed {
		return ShareChoice{People: map[string]string{}}
	}
	return first
}

func (views SharingViews) named(share Share) map[string]string {
	named := map[string]string{}
	for key, level := range share.People {
		views.addKnown(named, key, level)
	}
	return named
}

func (views SharingViews) addKnown(named map[string]string, key string, level string) {
	account, found := views.people.Find(key)
	if found {
		named[account.Name] = level
	}
}

func (views SharingViews) namesFor(place SharePlace) []string {
	names := []string{}
	for _, account := range views.people.Accounts {
		names = append(names, views.ifNotOwner(account.Name, place.Owner)...)
	}
	return names
}

func (SharingViews) ifNotOwner(name string, owner string) []string {
	names := accounts.AccountName{}
	if names.Key(name) == owner {
		return []string{}
	}
	return []string{name}
}
