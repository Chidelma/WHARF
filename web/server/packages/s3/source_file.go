package s3

import (
	"io"
	"os"
)

type SourceFile struct{}

func (SourceFile) Open(name string) (*os.File, int64, error) {
	file, err := os.Open(name)
	if err != nil {
		return nil, 0, err
	}
	size, err := file.Seek(0, io.SeekEnd)
	return file, size, err
}
