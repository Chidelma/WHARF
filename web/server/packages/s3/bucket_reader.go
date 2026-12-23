package s3

import "net/http"

type BucketReader struct {
	place Place
}

func (BucketReader) unsupported() []string {
	return []string{
		"accelerate", "acl", "analytics", "cors", "encryption", "intelligent-tiering", "inventory",
		"lifecycle", "logging", "metrics", "notification", "object-lock", "ownershipControls", "policy",
		"publicAccessBlock", "replication", "requestPayment", "tagging", "website", "versions", "versioning",
	}
}

func NewBucketReader(place Place) BucketReader {
	return BucketReader{place: place}
}

func (reader BucketReader) Read(request *http.Request) (*http.Response, error) {
	return reader.route(request.Method, QueryReader{}.Values(request.URL.RawQuery))
}

func (reader BucketReader) route(method string, values map[string]string) (*http.Response, error) {
	_, uploads := values["uploads"]
	if uploads {
		return NewUploadLists(reader.place).Uploads(values["prefix"])
	}
	return reader.plain(method, values)
}

func (reader BucketReader) plain(method string, values map[string]string) (*http.Response, error) {
	err := Subresources{}.Check(values, reader.unsupported())
	if err != nil {
		return nil, err
	}
	return reader.choose(method, values)
}

func (reader BucketReader) choose(method string, values map[string]string) (*http.Response, error) {
	_, location := values["location"]
	switch {
	case method == http.MethodHead:
		return Replies{}.Empty(), nil
	case location:
		return Replies{}.XML(http.StatusOK, reader.location()), nil
	}
	return reader.list(values)
}

func (BucketReader) location() string {
	document := NewXMLDocument()
	document.Root("LocationConstraint", func() {})
	return document.Finish()
}

func (reader BucketReader) list(values map[string]string) (*http.Response, error) {
	query, err := NewListQuery(values)
	if err != nil {
		return nil, err
	}
	err = reader.place.CheckKey(query.Prefix)
	if err != nil {
		return nil, err
	}
	listing := NewLister(reader.place.Folder, query).List()
	return Replies{}.XML(http.StatusOK, ListAnswer{}.XML(reader.place.Bucket, query, listing)), nil
}
