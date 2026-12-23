package s3

import (
	"cmp"
	"net/http"
)

type AskedRequest struct{}

func (AskedRequest) header() string {
	return "Yckr-Request-Method"
}

func (asked AskedRequest) Of(request *http.Request) *http.Request {
	copied := request.Clone(request.Context())
	copied.Method = cmp.Or(request.Header.Get(asked.header()), request.Method)
	return copied
}
