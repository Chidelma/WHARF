package caller

import (
	"net/http"
	"strings"
)

type BearerKey struct{}

func (BearerKey) kind() string {
	return "Bearer "
}

func (keys BearerKey) Read(request *http.Request) string {
	text, found := strings.CutPrefix(request.Header.Get("Authorization"), keys.kind())
	return keys.wharfsOnly(text, found)
}

func (BearerKey) wharfsOnly(text string, found bool) string {
	if found && strings.HasPrefix(text, MachineKey{}.Start()) {
		return text
	}
	return ""
}
