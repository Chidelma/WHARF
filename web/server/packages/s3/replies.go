package s3

import (
	"io"
	"net/http"
	"strings"
	"time"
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

func (Replies) WithETag(etag string) *http.Response {
	return &http.Response{StatusCode: http.StatusOK, Header: http.Header{"Etag": {etag}}, Body: http.NoBody}
}

func (Replies) NoContent() *http.Response {
	return &http.Response{StatusCode: http.StatusNoContent, Header: http.Header{}, Body: http.NoBody}
}

func (replies Replies) Fields(root string, fields []QueryPair) *http.Response {
	document := NewXMLDocument()
	document.Root(root, func() {
		replies.write(document, fields)
	})
	return replies.XML(http.StatusOK, document.Finish())
}

func (Replies) write(document *XMLDocument, fields []QueryPair) {
	for _, field := range fields {
		document.Text(field.Name, field.Value)
	}
}

func (replies Replies) Copied(root string, etag string, modified time.Time) *http.Response {
	return replies.Fields(root, []QueryPair{{Name: "LastModified", Value: IsoTime{}.Of(modified)}, {Name: "ETag", Value: etag}})
}

func (Replies) Empty() *http.Response {
	return &http.Response{StatusCode: http.StatusOK, Header: http.Header{}, Body: http.NoBody}
}
