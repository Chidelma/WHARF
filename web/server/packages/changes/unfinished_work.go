package changes

import (
	"encoding/hex"
	"os"
	"path/filepath"
	"strings"
	"time"
)

type UnfinishedWork struct{}

func (UnfinishedWork) keep() time.Duration {
	return 24 * time.Hour
}

func (UnfinishedWork) idLength() int {
	return 32
}

func (work UnfinishedWork) RemoveOld(folder string, now time.Time) {
	entries, _ := os.ReadDir(folder)
	for _, entry := range entries {
		work.visit(filepath.Join(folder, entry.Name()), entry, now)
	}
}

func (work UnfinishedWork) visit(path string, entry os.DirEntry, now time.Time) {
	switch {
	case work.isMadeHere(entry.Name()):
		work.removeWhenOld(path, now)
	case entry.IsDir():
		work.RemoveOld(path, now)
	}
}

func (work UnfinishedWork) isMadeHere(name string) bool {
	id, _, _ := strings.Cut(strings.TrimPrefix(name, "."), ".")
	_, err := hex.DecodeString(id)
	return ItemName{}.IsWork(name) && strings.HasPrefix(name, ".") && len(id) == work.idLength() && err == nil
}

func (work UnfinishedWork) removeWhenOld(path string, now time.Time) {
	if now.Sub(work.lastChange(path, now)) > work.keep() {
		os.RemoveAll(path)
	}
}

func (work UnfinishedWork) lastChange(path string, now time.Time) time.Time {
	latest := time.Time{}
	filepath.WalkDir(path, func(inner string, entry os.DirEntry, err error) error {
		latest = work.later(latest, entry, err)
		return nil
	})
	return work.knownOr(latest, now)
}

func (UnfinishedWork) later(latest time.Time, entry os.DirEntry, err error) time.Time {
	if err != nil {
		return latest
	}
	info, err := entry.Info()
	if err != nil || !info.ModTime().After(latest) {
		return latest
	}
	return info.ModTime()
}

func (UnfinishedWork) knownOr(latest time.Time, now time.Time) time.Time {
	if latest.IsZero() {
		return now
	}
	return latest
}
