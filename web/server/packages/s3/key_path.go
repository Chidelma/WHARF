package s3

import (
	"slices"
	"strings"

	"wharf/browse"
	"wharf/changes"
)

type KeyPath struct {
	Folders []string
	Name    string
}

func (KeyPath) separator() string {
	return "/"
}

func ParseKeyPath(key string) (KeyPath, error) {
	trimmed := strings.TrimRight(key, KeyPath{}.separator())
	parts := strings.Split(trimmed, KeyPath{}.separator())
	err := KeyPath{}.check(trimmed, parts)
	if err != nil {
		return KeyPath{}, err
	}
	return KeyPath{Folders: parts[:len(parts)-1], Name: parts[len(parts)-1]}, nil
}

func (path KeyPath) IsFolderKey(key string) bool {
	return strings.HasSuffix(key, path.separator())
}

func (path KeyPath) Parts() []string {
	return append(slices.Clone(path.Folders), path.Name)
}

func (path KeyPath) check(trimmed string, parts []string) error {
	broken := []bool{browse.RelativePath{}.Check(trimmed) != nil, slices.ContainsFunc(parts, path.unusable)}
	return Verdict{}.Refuse(slices.Contains(broken, true), Faults{}.BadKeyName())
}

func (KeyPath) unusable(part string) bool {
	return changes.ItemName{}.Check(part) != nil || browse.ItemNames{}.HiddenFromApps(part)
}
