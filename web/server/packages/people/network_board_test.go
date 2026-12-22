package people_test

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"

	"wharf/caller"
	"wharf/people"
	"wharf/settings"
	"wharf/testkit"
)

func networkBoard(t *testing.T, text string) (people.NetworkBoard, string) {
	path := filepath.Join(t.TempDir(), "server.json")
	testkit.NewCheck(t).NoError(os.WriteFile(path, []byte(text), 0o600))
	t.Setenv("WHARF_CONFIG", path)
	board, err := people.OpenNetworkBoard()
	testkit.NewCheck(t).NoError(err)
	return board, path
}

func TestSavingNamesTheHeaderAndItsProxies(t *testing.T) {
	board, path := networkBoard(t, `{"s3_listen":"a"}`)
	report, err := board.Save("Tailscale-User-Login", []string{"127.0.0.1", "100.64.0.0/10"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Tailscale-User-Login", report.PeopleFrom.Header)
	found, err := settings.Load(path)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("127.0.0.1/32", found.PeopleFrom.Proxies[0].String())
	testkit.NewCheck(t).Equal("a", found.S3Listen)
}

func TestABadAddressOrHeaderIsRefused(t *testing.T) {
	board, _ := networkBoard(t, `{}`)
	_, address := board.Save("X-User", []string{"nowhere"})
	_, header := board.Save("Cookie", []string{"127.0.0.1"})
	_, empty := board.Save("X-User", nil)
	testkit.NewCheck(t).True(address != nil && header != nil && empty != nil)
}

func TestRemovingForgetsTheHeader(t *testing.T) {
	board, _ := networkBoard(t, `{"people_from":{"header":"X-User","proxies":["127.0.0.1"]}}`)
	report, err := board.Remove()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(report.PeopleFrom == nil)
}

func TestAVisitWithoutAKeyIsNoted(t *testing.T) {
	board, _ := networkBoard(t, `{}`)
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.Header.Set("X-Forwarded-For", "127.0.0.1")
	request.Header.Set("X-User", "ada")
	people.FromRequest(request)
	report, err := board.Report()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("127.0.0.1", report.LastVisit.Address)
}

func TestAVisitWithAKeyIsNotNoted(t *testing.T) {
	board, _ := networkBoard(t, `{}`)
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.Header.Set("Authorization", "Bearer "+caller.MachineKey{}.Start()+"abc")
	request.Header.Set("X-User", "ada")
	people.FromRequest(request)
	report, err := board.Report()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(report.LastVisit == nil)
}

func TestSettingsThatCannotBeSavedAreReported(t *testing.T) {
	board, path := networkBoard(t, `{}`)
	testkit.NewCheck(t).NoError(os.Remove(path))
	_, saving := board.Save("X-User", []string{"127.0.0.1"})
	_, removing := board.Remove()
	testkit.NewCheck(t).True(saving != nil && removing != nil)
}

func TestNetworkSettingsThatCannotBeReadAgainAreReported(t *testing.T) {
	path := filepath.Join(t.TempDir(), "server.json")
	testkit.NewCheck(t).NoError(os.WriteFile(path, []byte(`{"admin_from":5}`), 0o600))
	_, err := people.NewNetworkBoard(settings.ServerSettings{File: path}).Remove()
	testkit.NewCheck(t).True(err != nil)
}
