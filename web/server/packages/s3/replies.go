package s3

import (
	"io"
	"net/http"
	"strings"
)

type Replies struct{}

func (Replies) kind() string {
	return "application/xml"
}

func (replies Replies) XML(status int, body string) *http.Response {
	return &http.Response{
		StatusCode:    status,
		Header:        http.Header{"Content-Type": {replies.kind()}},
		ContentLength: int64(len(body)),
		Body:          io.NopCloser(strings.NewReader(body)),
	}
}

func (Replies) Empty() *http.Response {
	return &http.Response{StatusCode: http.StatusOK, Header: http.Header{}, Body: http.NoBody}
}
