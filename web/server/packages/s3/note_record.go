package s3

import "io/fs"

type NoteRecord struct {
	Size     int64             `json:"size"`
	Modified uint64            `json:"modified"`
	ETag     string            `json:"etag"`
	Meta     map[string]string `json:"meta"`
}

func (record NoteRecord) Fits(info fs.FileInfo) bool {
	return record.fits(info.Size(), uint64(info.ModTime().UnixNano()))
}

func (record NoteRecord) fits(size int64, modified uint64) bool {
	return record.Size == size && record.Modified == modified
}
