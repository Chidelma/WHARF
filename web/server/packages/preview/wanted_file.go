package preview

import "net/http"

type WantedFile struct {
	Range         string
	ModifiedSince string
	Download      bool
}

func (WantedFile) From(request *http.Request) WantedFile {
	return WantedFile{
		Range:         request.Header.Get("Range"),
		ModifiedSince: request.Header.Get("If-Modified-Since"),
		Download:      request.URL.Query().Get("download") == "true",
	}
}
