package sharing

import (
	"maps"
	"slices"

	"wharf/accounts"
	"wharf/problem"
)

type ShareChoice struct {
	Everyone *string
	People   map[string]string
}

func (ShareChoice) viewLevel() string {
	return "view"
}

func (ShareChoice) editLevel() string {
	return "edit"
}

func (choice ShareChoice) CheckLevels() error {
	return choice.refuseLevels(slices.ContainsFunc(choice.levels(), choice.isUnknown))
}

func (choice ShareChoice) Keys(people accounts.AccountBook) (map[string]string, error) {
	return choice.keyed(), choice.refuseNames(slices.ContainsFunc(choice.names(), choice.isStranger(people)))
}

func (choice ShareChoice) Same(other ShareChoice) bool {
	return choice.sameEveryone(other.Everyone) && maps.Equal(choice.People, other.People)
}

func (choice ShareChoice) levels() []string {
	levels := slices.Collect(maps.Values(choice.People))
	if choice.Everyone != nil {
		levels = append(levels, *choice.Everyone)
	}
	return levels
}

func (choice ShareChoice) isUnknown(level string) bool {
	return level != choice.viewLevel() && level != choice.editLevel()
}

func (ShareChoice) refuseLevels(unknown bool) error {
	if unknown {
		return problem.Messages{}.BadLevel()
	}
	return nil
}

func (choice ShareChoice) names() []string {
	return slices.Sorted(maps.Keys(choice.People))
}

func (ShareChoice) isStranger(people accounts.AccountBook) func(string) bool {
	return func(name string) bool {
		_, found := people.Find(name)
		return !found
	}
}

func (ShareChoice) refuseNames(stranger bool) error {
	if stranger {
		return problem.Messages{}.NoSuchPerson()
	}
	return nil
}

func (choice ShareChoice) keyed() map[string]string {
	keyed := map[string]string{}
	for _, name := range choice.names() {
		keyed[accounts.AccountName{}.Key(name)] = choice.People[name]
	}
	return keyed
}

func (choice ShareChoice) sameEveryone(other *string) bool {
	if choice.Everyone == nil || other == nil {
		return choice.Everyone == other
	}
	return *choice.Everyone == *other
}
