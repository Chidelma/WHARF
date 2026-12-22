package mirrors

import (
	"os"
	"path/filepath"
	"slices"
)

type DriveFinder struct {
	saved   string
	driveId string
}

func NewDriveFinder(pair Pair) DriveFinder {
	return DriveFinder{saved: pair.Drive, driveId: pair.DriveId}
}

func (finder DriveFinder) Find() (string, bool) {
	places := finder.places()
	index := slices.IndexFunc(places, finder.Marked)
	if index < 0 {
		return "", false
	}
	return places[index], true
}

func (finder DriveFinder) Marked(place string) bool {
	return finder.driveId != "" && NewDriveMarker(place).Read() == finder.driveId
}

func (finder DriveFinder) places() []string {
	parent := filepath.Dir(finder.saved)
	places := []string{finder.saved}
	entries, _ := os.ReadDir(parent)
	for _, entry := range entries {
		places = append(places, filepath.Join(parent, entry.Name()))
	}
	return places
}
