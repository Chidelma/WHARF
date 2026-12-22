package drives

import (
	"encoding/json"
	"os"
	"path/filepath"
	"slices"

	"wharf/settings"
)

type MirrorPairs struct {
	Pairs []MirrorPair `json:"pairs"`
}

func (MirrorPairs) folderName() string {
	return "server-mirrors"
}

func (MirrorPairs) fileName() string {
	return "pairs.json"
}

func LoadMirrorPairs(folder string) MirrorPairs {
	pairs := MirrorPairs{}
	data, _ := os.ReadFile(filepath.Join(folder, pairs.folderName(), pairs.fileName()))
	_ = json.Unmarshal(data, &pairs)
	return pairs
}

func (pairs MirrorPairs) Use(id string, shared []settings.SharedDrive) bool {
	return slices.ContainsFunc(pairs.Pairs, func(pair MirrorPair) bool {
		return pairs.idOf(pair.Drive, shared) == id
	})
}

func (pairs MirrorPairs) UseBucket(endpoint string, bucket string) bool {
	return slices.ContainsFunc(pairs.Pairs, func(pair MirrorPair) bool {
		return pair.SameBucket(endpoint, bucket)
	})
}

func (pairs MirrorPairs) idOf(path string, shared []settings.SharedDrive) string {
	real := pairs.real(path)
	index := slices.IndexFunc(shared, func(drive settings.SharedDrive) bool {
		return pairs.real(drive.Path) == real
	})
	return pairs.keyOf(path, index, shared)
}

func (MirrorPairs) keyOf(path string, index int, shared []settings.SharedDrive) string {
	if index < 0 {
		return DriveKey{}.Of(path)
	}
	return DriveKey{}.Of(shared[index].Path)
}

func (MirrorPairs) real(path string) string {
	real, err := filepath.EvalSymlinks(path)
	if err != nil {
		return path
	}
	return real
}
