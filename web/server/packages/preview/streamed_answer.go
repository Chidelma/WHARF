package preview

import (
	"errors"
	"io"
	"net/http"
)

type StreamedAnswer struct{}

func (answers StreamedAnswer) Of(status int, header http.Header, length int64, write func(io.Writer) error) *http.Response {
	reader, writer := io.Pipe()
	go answers.fill(writer, write)
	return &http.Response{StatusCode: status, Header: header, Body: reader, ContentLength: length}
}

func (answers StreamedAnswer) fill(writer *io.PipeWriter, write func(io.Writer) error) {
	_ = writer.CloseWithError(answers.failure(write(writer)))
}

func (StreamedAnswer) failure(err error) error {
	if errors.Is(err, io.EOF) {
		return io.ErrUnexpectedEOF
	}
	return err
}
