package computer

import (
	"encoding/json"
	"maps"
	"os"

	"wharf/changes"
)

type Ledger[Entry any] struct {
	path  string
	stale func(Entry) bool
}

func NewLedger[Entry any](path string, stale func(Entry) bool) Ledger[Entry] {
	return Ledger[Entry]{path: path, stale: stale}
}

func (ledger Ledger[Entry]) Read() map[string]Entry {
	kept := map[string]Entry{}
	text, _ := os.ReadFile(ledger.path)
	_ = json.Unmarshal(text, &kept)
	maps.DeleteFunc(kept, func(_ string, entry Entry) bool { return ledger.stale(entry) })
	return kept
}

func (ledger Ledger[Entry]) Change(edit func(map[string]Entry)) error {
	return changes.NewFileLock(ledger.path + ".lock").Hold(func() error {
		kept := ledger.Read()
		edit(kept)
		return ledger.save(kept)
	})
}

func (ledger Ledger[Entry]) save(kept map[string]Entry) error {
	text, _ := json.Marshal(kept)
	return changes.AtomicText{}.Write(ledger.path, string(text))
}
