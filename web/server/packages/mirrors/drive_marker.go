package mirrors

import (
	"crypto/rand"
	"encoding/hex"
	"os"
	"path/filepath"
	"strings"
)

type DriveMarker struct {
	drive string
}

func NewDriveMarker(drive string) DriveMarker {
	return DriveMarker{drive: drive}
}

func (DriveMarker) FileName() string {
	return ".wharf-drive"
}

func (DriveMarker) idBytes() int {
	return 16
}

func (marker DriveMarker) path() string {
	return filepath.Join(marker.drive, marker.FileName())
}

func (marker DriveMarker) Read() string {
	text, _ := os.ReadFile(marker.path())
	return strings.TrimSpace(string(text))
}

func (marker DriveMarker) Write(id string) error {
	return os.WriteFile(marker.path(), []byte(id+"\n"), 0o644)
}

func (marker DriveMarker) IdOrNew() string {
	id := marker.Read()
	if id == "" {
		return marker.newId()
	}
	return id
}

func (marker DriveMarker) newId() string {
	random := make([]byte, marker.idBytes())
	_, _ = rand.Read(random)
	return hex.EncodeToString(random)
}
