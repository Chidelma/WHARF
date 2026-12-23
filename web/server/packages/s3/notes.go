package s3

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"os"
	"path/filepath"
	"slices"
	"strings"
)

type Notes struct {
	root string
}

func (Notes) groupLetters() int {
	return 2
}

func NewNotes(root string) Notes {
	return Notes{root: Notes{}.real(root)}
}

func (notes Notes) Read(path string) (NoteRecord, bool) {
	info, err := os.Lstat(path)
	if err != nil {
		return NoteRecord{}, false
	}
	records := []NoteRecord{notes.parsed(AttributeReader{}.Read(path)), notes.parsed(notes.shelved(path))}
	index := slices.IndexFunc(records, func(record NoteRecord) bool {
		return record.Fits(info)
	})
	return notes.at(records, index)
}

func (Notes) real(root string) string {
	real, err := filepath.EvalSymlinks(root)
	if err != nil {
		return root
	}
	return real
}

func (Notes) at(records []NoteRecord, index int) (NoteRecord, bool) {
	if index < 0 {
		return NoteRecord{}, false
	}
	return records[index], true
}

func (Notes) parsed(data []byte) NoteRecord {
	record := NoteRecord{}
	_ = json.Unmarshal(data, &record)
	return record
}

func (notes Notes) shelved(path string) []byte {
	data, _ := os.ReadFile(notes.shelfPath(path))
	return data
}

func (notes Notes) shelfPath(path string) string {
	inside := strings.TrimPrefix(strings.TrimPrefix(path, notes.root), string(filepath.Separator))
	digest := sha256.Sum256([]byte(inside))
	name := hex.EncodeToString(digest[:])
	return filepath.Join(notes.root, ".wharf", "notes", name[:notes.groupLetters()], name)
}
