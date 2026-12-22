package uploads

import (
	"context"
	"io"
)

type timedReader struct {
	ctx    context.Context
	source io.Reader
}

func (reader timedReader) Read(bytes []byte) (int, error) {
	err := reader.ctx.Err()
	if err != nil {
		return 0, err
	}
	return reader.source.Read(bytes)
}
