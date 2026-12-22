package passes

import (
	"bufio"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"maps"
	"os"
	"slices"
)

type RecordFile struct {
	path string
}

func NewRecordFile(path string) RecordFile {
	return RecordFile{path: path}
}

func (record RecordFile) Load() (map[string]SyncedFile, error) {
	file, err := os.Open(record.path)
	if errors.Is(err, fs.ErrNotExist) {
		return map[string]SyncedFile{}, nil
	}
	if err != nil {
		return nil, record.broken(err)
	}
	defer file.Close()
	return record.parsed(json.NewDecoder(bufio.NewReader(file)))
}

func (record RecordFile) parsed(lines *json.Decoder) (map[string]SyncedFile, error) {
	header := recordHeader{}
	err := lines.Decode(&header)
	if err != nil || header != header.current() {
		return nil, record.broken(errors.New("its format is unknown"))
	}
	return record.entries(lines)
}

func (record RecordFile) entries(lines *json.Decoder) (map[string]SyncedFile, error) {
	files := map[string]SyncedFile{}
	var err error
	for err == nil {
		line := recordLine{}
		err = lines.Decode(&line)
		files[line.Path] = line.file()
	}
	delete(files, "")
	return files, record.unlessEnded(err)
}

func (record RecordFile) unlessEnded(err error) error {
	if errors.Is(err, io.EOF) {
		return nil
	}
	return record.broken(err)
}

func (record RecordFile) Save(files map[string]SyncedFile) error {
	temporary := record.path + ".tmp"
	err := record.write(temporary, files)
	if err != nil {
		return record.broken(err)
	}
	return record.broken(os.Rename(temporary, record.path))
}

func (record RecordFile) write(path string, files map[string]SyncedFile) error {
	file, err := os.Create(path)
	if err != nil {
		return err
	}
	buffer := bufio.NewWriter(file)
	lines := json.NewEncoder(buffer)
	lines.SetEscapeHTML(false)
	written := lines.Encode(recordHeader{}.current())
	for _, path := range slices.Sorted(maps.Keys(files)) {
		written = errors.Join(written, lines.Encode(recordLine{}.of(path, files[path])))
	}
	return errors.Join(written, buffer.Flush(), file.Sync(), file.Close())
}

func (record RecordFile) broken(err error) error {
	if err == nil {
		return nil
	}
	return fmt.Errorf("could not read or write the sync record %s: %w", record.path, err)
}
