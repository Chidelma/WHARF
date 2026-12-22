package s3

import (
	"crypto/sha256"
	"fmt"
	"io/fs"
)

type ETag struct{}

func (ETag) digestBytes() int {
	return 16
}

func (tag ETag) Of(notes Notes, path string, info fs.FileInfo) string {
	record, found := notes.Read(path)
	return tag.chosen(record, found, info)
}

func (tag ETag) chosen(record NoteRecord, found bool, info fs.FileInfo) string {
	if found {
		return record.ETag
	}
	return tag.guessed(info)
}

func (tag ETag) guessed(info fs.FileInfo) string {
	digest := sha256.Sum256(fmt.Appendf(nil, "%d:%d", info.Size(), info.ModTime().UnixNano()))
	return fmt.Sprintf(`"%x-1"`, digest[:tag.digestBytes()])
}
