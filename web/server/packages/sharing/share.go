package sharing

import (
	"path"
	"strings"
)

type Share struct {
	Id       string            `json:"id"`
	Label    string            `json:"label"`
	Place    SharePlace        `json:"place"`
	Everyone *string           `json:"everyone,omitempty"`
	People   map[string]string `json:"people,omitempty"`
}

func (Share) editLevel() string {
	return "edit"
}

func (share Share) LevelFor(key string) string {
	return share.higher(share.everyoneLevel(), share.People[key])
}

func (share Share) everyoneLevel() string {
	if share.Everyone == nil {
		return ""
	}
	return *share.Everyone
}

func (share Share) higher(first string, second string) string {
	if first == share.editLevel() || second == "" {
		return first
	}
	return second
}

func (share Share) ForEveryone() bool {
	return share.Everyone != nil
}

func (share Share) Parent() string {
	index := strings.LastIndex(share.Place.Path, "/")
	if index < 0 {
		return ""
	}
	return share.Place.Path[:index]
}

func (share Share) LastName() string {
	return path.Base("/" + share.Place.Path)
}

func (share Share) IsOpen() bool {
	return share.Everyone != nil || len(share.People) > 0
}
