package mirrors

import (
	"os"
	"path/filepath"
	"strings"
)

type RestoreMark struct {
	drive  string
	pairId string
}

func NewRestoreMark(drive string, pairId string) RestoreMark {
	return RestoreMark{drive: drive, pairId: pairId}
}

func (RestoreMark) FileName() string {
	return ".wharf-restore"
}

func (mark RestoreMark) path() string {
	return filepath.Join(mark.drive, mark.FileName())
}

func (mark RestoreMark) Write() error {
	return os.WriteFile(mark.path(), []byte(mark.pairId+"\n"), 0o644)
}

func (mark RestoreMark) Present() bool {
	text, err := os.ReadFile(mark.path())
	return err == nil && strings.TrimSpace(string(text)) == mark.pairId
}

func (mark RestoreMark) Remove() {
	_ = os.Remove(mark.path())
}
