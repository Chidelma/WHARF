package s3

import (
	"net/http"
	"strings"
)

type SignedMark struct{}

func (mark SignedMark) Present(request *http.Request) bool {
	_, linked := QueryReader{}.Values(request.URL.RawQuery)[ClaimReader{}.linkMethod()]
	return mark.marked(request.Header.Get("Authorization"), linked)
}

func (SignedMark) marked(authorization string, linked bool) bool {
	return linked || strings.HasPrefix(authorization, "AWS")
}
