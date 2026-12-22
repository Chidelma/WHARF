package remote

import (
	"io"
	"time"
)

type stallReader struct {
	source io.Reader
	timer  *time.Timer
	limit  time.Duration
}

func (reader stallReader) Read(target []byte) (int, error) {
	reader.timer.Reset(reader.limit)
	return reader.source.Read(target)
}
