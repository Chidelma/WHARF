package s3

import (
	"net/http"
	"os"
	"slices"
	"strings"

	"wharf/browse"
)

type ObjectReader struct {
	place Place
}

func (ObjectReader) unsupported() []string {
	return []string{"acl", "attributes", "legal-hold", "retention", "torrent"}
}

func NewObjectReader(place Place) ObjectReader {
	return ObjectReader{place: place}
}

func (reader ObjectReader) Read(request *http.Request, key string) (*http.Response, error) {
	return reader.route(request, key, QueryReader{}.Values(request.URL.RawQuery))
}

func (reader ObjectReader) route(request *http.Request, key string, values map[string]string) (*http.Response, error) {
	id, upload := values["uploadId"]
	if upload {
		return NewUploadLists(reader.place).Parts(key, id)
	}
	return reader.plain(request, key, values)
}

func (reader ObjectReader) plain(request *http.Request, key string, values map[string]string) (*http.Response, error) {
	err := Subresources{}.Check(values, reader.unsupported())
	if err != nil {
		return nil, err
	}
	file, err := reader.File(key)
	if err != nil {
		return nil, err
	}
	return reader.answer(file, request, values)
}

func (reader ObjectReader) File(key string) (string, error) {
	err := reader.checkName(key)
	if err != nil {
		return "", err
	}
	real, err := browse.NewFolderReader(browse.NewPrivateFolders(nil)).RealItem(reader.place.Folder, key)
	if err != nil {
		return "", Faults{}.NoSuchKey()
	}
	return real, reader.checkRegular(real)
}

func (ObjectReader) checkName(key string) error {
	hidden := slices.ContainsFunc(strings.Split(key, "/"), browse.ItemNames{}.HiddenFromApps)
	badPath := browse.RelativePath{}.Check(key)
	if hidden || badPath != nil {
		return Faults{}.NoSuchKey()
	}
	return nil
}

func (ObjectReader) checkRegular(real string) error {
	info, err := os.Stat(real)
	if err != nil || !info.Mode().IsRegular() {
		return Faults{}.NoSuchKey()
	}
	return nil
}

func (reader ObjectReader) answer(file string, request *http.Request, values map[string]string) (*http.Response, error) {
	_, tagging := values["tagging"]
	if tagging {
		return Replies{}.XML(http.StatusOK, reader.noTags()), nil
	}
	return NewObjectServer(reader.place.Folder).Serve(file, request, values)
}

func (ObjectReader) noTags() string {
	document := NewXMLDocument()
	document.Root("Tagging", func() {
		document.Element("TagSet", func() {})
	})
	return document.Finish()
}
