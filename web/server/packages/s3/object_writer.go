package s3

import (
	"crypto/md5"
	"crypto/rand"
	"encoding/hex"
	"errors"
	"io"
	"io/fs"
	"os"
	"path/filepath"
)

type ObjectWriter struct {
	root   string
	target string
	work   string
}

func (ObjectWriter) idBytes() int {
	return 16
}

func (ObjectWriter) mode() fs.FileMode {
	return 0o644
}

func (ObjectWriter) ending() string {
	return ".wharf-upload"
}

func OpenObjectWriter(root string, key KeyPath) (ObjectWriter, error) {
	folder, err := KeyFolders{}.Make(root, key.Folders)
	if err != nil {
		return ObjectWriter{}, err
	}
	work := filepath.Join(folder, "."+ObjectWriter{}.freshName()+ObjectWriter{}.ending())
	return ObjectWriter{root: root, target: filepath.Join(folder, key.Name), work: work}, nil
}

func (writer ObjectWriter) Save(source io.Reader, details PutDetails) (NoteRecord, error) {
	defer os.Remove(writer.work)
	digest, err := writer.fill(source)
	if err != nil {
		return NoteRecord{}, err
	}
	err = details.CheckDigest(digest)
	if err != nil {
		return NoteRecord{}, err
	}
	return writer.place(`"`+hex.EncodeToString(digest)+`"`, details.Meta)
}

func (writer ObjectWriter) freshName() string {
	random := make([]byte, writer.idBytes())
	_, _ = rand.Read(random)
	return hex.EncodeToString(random)
}

func (writer ObjectWriter) fill(source io.Reader) ([]byte, error) {
	file, err := os.OpenFile(writer.work, os.O_CREATE|os.O_EXCL|os.O_WRONLY, writer.mode())
	if err != nil {
		return nil, err
	}
	digest := md5.New()
	_, err = io.Copy(io.MultiWriter(file, digest), source)
	return digest.Sum(nil), errors.Join(err, file.Sync(), file.Close())
}

func (writer ObjectWriter) place(etag string, meta map[string]string) (NoteRecord, error) {
	err := writer.checkTarget()
	if err != nil {
		return NoteRecord{}, err
	}
	record, err := writer.noted(etag, meta)
	if err != nil {
		return NoteRecord{}, err
	}
	return record, os.Rename(writer.work, writer.target)
}

func (writer ObjectWriter) noted(etag string, meta map[string]string) (NoteRecord, error) {
	info, err := os.Stat(writer.work)
	if err != nil {
		return NoteRecord{}, err
	}
	record := NoteRecord{Size: info.Size(), Modified: uint64(info.ModTime().UnixNano()), ETag: etag, Meta: meta}
	return record, NewNoteWriter(writer.root).Ahead(writer.work, writer.target, record)
}

func (writer ObjectWriter) checkTarget() error {
	info, err := os.Lstat(writer.target)
	if err == nil && !info.Mode().IsRegular() {
		return Faults{}.NameInUse("A folder or link already has this key's name.")
	}
	return nil
}
