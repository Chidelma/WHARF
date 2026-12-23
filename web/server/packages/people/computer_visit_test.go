package people_test

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"
	"time"

	"wharf/computer"
	"wharf/people"
	"wharf/testkit"
)

func TestASignedInVisitorIsAtTheComputer(t *testing.T) {
	folder := t.TempDir()
	testkit.NewCheck(t).NoError(os.WriteFile(filepath.Join(folder, "server.json"), []byte("{}"), 0o644))
	t.Setenv("WHARF_CONFIG", filepath.Join(folder, "server.json"))
	token, err := computer.NewSessions(folder, time.Now).Start()
	testkit.NewCheck(t).NoError(err)
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	testkit.NewCheck(t).True(!people.FromRequest(request).Machine)
	request.AddCookie(&http.Cookie{Name: "wharf_session", Value: token})
	who := people.FromRequest(request)
	testkit.NewCheck(t).True(who.Admin && who.Machine && who.Problem == "")
}
