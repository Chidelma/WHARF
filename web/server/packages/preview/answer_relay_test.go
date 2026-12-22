package preview

import (
	"errors"
	"io"
	"net/http"
	"testing"

	"wharf/testkit"
)

func TestAFileThatEndsEarlyFailsTheDownload(t *testing.T) {
	relay := newAnswerRelay(http.Header{"Content-Length": {"10"}})
	relay.WriteHeader(200)
	go relay.Finish()
	_, err := io.ReadAll((<-relay.ready).Body)
	testkit.NewCheck(t).True(errors.Is(err, io.ErrUnexpectedEOF))
}
