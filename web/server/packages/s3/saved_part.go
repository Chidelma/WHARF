package s3

import "time"

type SavedPart struct {
	Number   int
	ETag     string
	Size     int64
	Modified time.Time
}
