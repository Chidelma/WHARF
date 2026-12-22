package s3

import "time"

type Entry struct {
	Folder   bool
	Key      string
	Size     int64
	Modified time.Time
	ETag     string
}
