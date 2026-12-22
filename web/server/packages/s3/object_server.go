package s3

import (
	"net/http"
	"os"
	"strings"

	"wharf/preview"
)

type ObjectServer struct {
	notes Notes
}

func (ObjectServer) rangeHeader() string {
	return "Range"
}

func (ObjectServer) forwarded() []string {
	return []string{"Range", "If-Match", "If-None-Match", "If-Modified-Since", "If-Unmodified-Since", "If-Range"}
}

func NewObjectServer(root string) ObjectServer {
	return ObjectServer{notes: NewNotes(root)}
}

func (server ObjectServer) Serve(file string, request *http.Request, values map[string]string) (*http.Response, error) {
	info, err := os.Stat(file)
	if err != nil {
		return nil, Faults{}.NoSuchKey()
	}
	header := http.Header{}
	header.Set("Content-Type", preview.ContentKind{}.Of(file))
	header.Set("ETag", ETag{}.Of(server.notes, file, info))
	response, err := preview.FileAnswer{}.Serve(file, header, server.wanted(request))
	if err != nil {
		return nil, err
	}
	record, _ := server.notes.Read(file)
	Meta{}.Apply(response.Header, record.Meta)
	Meta{}.Apply(response.Header, Meta{}.AskedFor(values))
	return response, nil
}

func (server ObjectServer) wanted(request *http.Request) *http.Request {
	header := http.Header{}
	for _, name := range server.forwarded() {
		server.keep(header, request.Header.Get(name), name)
	}
	server.dropManyRanges(header)
	return &http.Request{Method: request.Method, Header: header}
}

func (ObjectServer) keep(header http.Header, value string, name string) {
	if value != "" {
		header.Set(name, value)
	}
}

func (server ObjectServer) dropManyRanges(header http.Header) {
	if strings.Contains(header.Get(server.rangeHeader()), ",") {
		header.Del(server.rangeHeader())
	}
}
