package s3

import (
	"net/http"
	"strings"
)

type CopySource struct {
	Bucket string
	Key    string
}

func (CopySource) header() string {
	return "X-Amz-Copy-Source"
}

func (source CopySource) Present(headers http.Header) bool {
	return headers.Get(source.header()) != ""
}

func ReadCopySource(headers http.Header) (CopySource, error) {
	text, _, _ := strings.Cut(headers.Get(CopySource{}.header()), "?versionId=")
	bucket, key, found := strings.Cut(strings.TrimLeft(PercentText{}.Decode(text), "/"), "/")
	return CopySource{Bucket: bucket, Key: key}, CopySource{}.problemOf(text, found)
}

func (CopySource) problemOf(text string, found bool) error {
	switch {
	case text == "":
		return Faults{}.MissingCopySource()
	case !found:
		return Faults{}.BadCopySource()
	}
	return nil
}
