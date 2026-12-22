package containers

import (
	"path"
	"strings"
)

type Spot struct {
	Root  string
	Base  string
	Rest  string
	Label string
}

func (spot Spot) Path() string {
	return path.Join(spot.Base, spot.Rest)
}

func (spot Spot) Full() string {
	return path.Join(spot.Root, spot.Path())
}

func (spot Spot) IsTop() bool {
	return spot.Base != "" && spot.Rest == ""
}

func (spot Spot) Shown(item string) string {
	rest := strings.TrimLeft(strings.TrimPrefix(item, spot.Base), "/")
	return spot.joined(spot.Label, rest)
}

func (Spot) joined(folder string, name string) string {
	if folder == "" || name == "" {
		return folder + name
	}
	return folder + "/" + name
}
