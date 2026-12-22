package accounts

import (
	"encoding/json"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
)

type PrivateFile struct {
	path string
}

func NewPrivateFile(path string) PrivateFile {
	return PrivateFile{path: path}
}

func (PrivateFile) mode() fs.FileMode {
	return 0o600
}

func (PrivateFile) newEnding() string {
	return ".new"
}

func (file PrivateFile) Read(into any) error {
	data, err := os.ReadFile(file.path)
	if errors.Is(err, fs.ErrNotExist) {
		return nil
	}
	if err != nil {
		return err
	}
	return json.Unmarshal(data, into)
}

func (file PrivateFile) Write(value any) error {
	data, _ := json.MarshalIndent(value, "", "  ")
	if err := os.MkdirAll(filepath.Dir(file.path), 0o755); err != nil {
		return err
	}
	temporary := file.temporaryPath()
	if err := file.writeSynced(temporary, data); err != nil {
		return err
	}
	return os.Rename(temporary, file.path)
}

func (file PrivateFile) temporaryPath() string {
	return file.path[:len(file.path)-len(filepath.Ext(file.path))] + file.newEnding()
}

func (file PrivateFile) writeSynced(path string, data []byte) error {
	output, err := os.OpenFile(path, os.O_CREATE|os.O_WRONLY|os.O_TRUNC, file.mode())
	if err != nil {
		return err
	}
	defer output.Close()
	return errors.Join(output.Chmod(file.mode()), file.writeAll(output, data), output.Sync())
}

func (PrivateFile) writeAll(output *os.File, data []byte) error {
	_, err := output.Write(data)
	return err
}
