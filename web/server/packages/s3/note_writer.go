package s3

import (
	"encoding/json"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"time"

	"wharf/changes"
)

type NoteWriter struct {
	notes Notes
}

func (NoteWriter) mode() fs.FileMode {
	return 0o755
}

func NewNoteWriter(root string) NoteWriter {
	return NoteWriter{notes: NewNotes(root)}
}

func (writer NoteWriter) Ahead(part string, target string, record NoteRecord) error {
	data, _ := json.Marshal(record)
	return writer.orShelve(writer.attach(part, data, record.Modified), target, data)
}

func (writer NoteWriter) Forget(target string) {
	_ = os.Remove(writer.notes.shelfPath(target))
}

func (writer NoteWriter) attach(part string, data []byte, modified uint64) error {
	err := AttributeWriter{}.Write(part, data)
	if err != nil {
		return err
	}
	return os.Chtimes(part, time.Time{}, time.Unix(0, int64(modified)))
}

func (writer NoteWriter) orShelve(attached error, target string, data []byte) error {
	if attached == nil {
		return nil
	}
	return writer.shelve(target, data)
}

func (writer NoteWriter) shelve(target string, data []byte) error {
	path := writer.notes.shelfPath(target)
	made := os.MkdirAll(filepath.Dir(path), writer.mode())
	return errors.Join(made, changes.AtomicText{}.Write(path, string(data)))
}
