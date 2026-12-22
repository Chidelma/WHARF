package preview

import (
	"io"
	"net/http"
	"strconv"
)

type answerRelay struct {
	header  http.Header
	ready   chan *http.Response
	reader  *io.PipeReader
	writer  *io.PipeWriter
	length  int64
	written int64
}

func newAnswerRelay(header http.Header) *answerRelay {
	reader, writer := io.Pipe()
	return &answerRelay{header: header, ready: make(chan *http.Response, 1), reader: reader, writer: writer}
}

func (relay *answerRelay) Header() http.Header {
	return relay.header
}

func (relay *answerRelay) WriteHeader(status int) {
	relay.length = relay.lengthOf(status)
	relay.ready <- &http.Response{StatusCode: status, Header: relay.header.Clone(), Body: relay.reader, ContentLength: relay.length}
}

func (relay *answerRelay) Write(data []byte) (int, error) {
	count, err := relay.writer.Write(data)
	relay.written += int64(count)
	return count, err
}

func (relay *answerRelay) Finish() {
	_ = relay.writer.CloseWithError(relay.shortage())
}

func (relay *answerRelay) lengthOf(status int) int64 {
	if status == http.StatusNotModified {
		return 0
	}
	return relay.statedLength()
}

func (relay *answerRelay) statedLength() int64 {
	length, err := strconv.ParseInt(relay.header.Get("Content-Length"), 10, 64)
	if err != nil {
		return -1
	}
	return length
}

func (relay *answerRelay) shortage() error {
	if relay.written < relay.length {
		return io.ErrUnexpectedEOF
	}
	return nil
}
