package remote

import (
	"bytes"
	"crypto/sha256"
	"encoding/hex"
	"io"
)

type filePart struct {
	source io.ReaderAt
	offset int64
	length int64
}

func (filePart) ofBytes(data []byte) filePart {
	return filePart{source: bytes.NewReader(data), length: int64(len(data))}
}

func (part filePart) reader() io.Reader {
	return io.NewSectionReader(part.source, part.offset, part.length)
}

func (part filePart) hash() (string, error) {
	digest := sha256.New()
	_, err := io.Copy(digest, part.reader())
	return hex.EncodeToString(digest.Sum(nil)), err
}
