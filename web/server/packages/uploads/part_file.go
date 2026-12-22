package uploads

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"io"
	"os"
	"path/filepath"
)

type partFile struct {
	path string
}

func newPartFile(folder string) partFile {
	return partFile{path: filepath.Join(folder, "."+partFile{}.freshId()+".wharf-upload")}
}

func (partFile) idBytes() int {
	return 16
}

func (partFile) batchBytes() int {
	return 1024 * 1024
}

func (part partFile) freshId() string {
	random := make([]byte, part.idBytes())
	rand.Read(random)
	return hex.EncodeToString(random)
}

func (part partFile) Fill(ctx context.Context, staged string) (string, error) {
	input, err := os.Open(staged)
	if err != nil {
		return "", err
	}
	defer input.Close()
	return part.fill(timedReader{ctx: ctx, source: input})
}

func (part partFile) MoveTo(name string) error {
	return os.Rename(part.path, filepath.Join(filepath.Dir(part.path), name))
}

func (part partFile) Remove() {
	os.Remove(part.path)
}

func (part partFile) fill(input io.Reader) (string, error) {
	output, err := os.OpenFile(part.path, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0o644)
	if err != nil {
		return "", err
	}
	hash := sha256.New()
	_, err = io.CopyBuffer(io.MultiWriter(output, hash), input, make([]byte, part.batchBytes()))
	return hex.EncodeToString(hash.Sum(nil)), errors.Join(err, output.Sync(), output.Close())
}
