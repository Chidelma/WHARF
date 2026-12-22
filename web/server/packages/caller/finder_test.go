package caller_test

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"

	"wharf/caller"
	"wharf/network"
	"wharf/settings"
	"wharf/testkit"
)

func loopback() network.AddressList {
	address, _ := network.ParseAddressRange("127.0.0.1")
	return network.AddressList{address}
}

func homeSettings() settings.ServerSettings {
	people := settings.PeopleSource{Header: "Tailscale-User-Login", Proxies: loopback()}
	return settings.ServerSettings{AdminFrom: loopback(), PeopleFrom: &people}
}

func requestFrom(client string, hops string) *http.Request {
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.Header.Set("X-Real-Ip", client)
	request.Header.Set("X-Forwarded-For", hops)
	return request
}

func TestADirectLoopbackCallerIsTheAdmin(t *testing.T) {
	who := caller.NewFinder(homeSettings()).Find(requestFrom("127.0.0.1", "127.0.0.1"))
	check := testkit.NewCheck(t)
	check.True(who.Admin)
	check.Equal("admin", who.User())
	check.Equal("Admin", who.Roles()[0])
}

func TestAPersonComesThroughTheVpnProxy(t *testing.T) {
	request := requestFrom("100.100.1.2", "100.100.1.2, 127.0.0.1")
	request.Header.Set("Tailscale-User-Login", "ada@example.test")
	who := caller.NewFinder(homeSettings()).Find(request)
	check := testkit.NewCheck(t)
	check.True(!who.Admin)
	check.Equal("ada@example.test", who.User())
	check.Equal("Person", who.Roles()[0])
}

func TestTheVpnHeaderNeverMakesAnAdmin(t *testing.T) {
	request := requestFrom("127.0.0.1", "127.0.0.1")
	request.Header.Set("Tailscale-User-Login", "ada@example.test")
	who := caller.NewFinder(homeSettings()).Find(request)
	testkit.NewCheck(t).True(!who.Admin)
	testkit.NewCheck(t).Equal("ada@example.test", who.Name)
}

func TestAProxiedLoopbackClientIsNotTheAdmin(t *testing.T) {
	who := caller.NewFinder(homeSettings()).Find(requestFrom("127.0.0.1", "127.0.0.1, 127.0.0.1"))
	testkit.NewCheck(t).True(!who.Known())
}

func TestANameFromAStrangerIsIgnored(t *testing.T) {
	request := requestFrom("192.168.8.9", "192.168.8.9")
	request.Header.Set("Tailscale-User-Login", "ada@example.test")
	who := caller.NewFinder(homeSettings()).Find(request)
	testkit.NewCheck(t).True(!who.Known())
}

func TestWithoutPeopleSettingsNobodyIsNamed(t *testing.T) {
	request := requestFrom("100.100.1.2", "100.100.1.2, 127.0.0.1")
	request.Header.Set("Tailscale-User-Login", "ada@example.test")
	who := caller.NewFinder(settings.ServerSettings{AdminFrom: loopback()}).Find(request)
	testkit.NewCheck(t).True(!who.Known())
}

func TestThePeerAddressIsUsedWithoutTheRealAddressHeader(t *testing.T) {
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.RemoteAddr = "127.0.0.1:0"
	who := caller.NewFinder(homeSettings()).Find(request)
	testkit.NewCheck(t).True(who.Admin)
}

func TestAPeerWithoutAPortIsRead(t *testing.T) {
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.RemoteAddr = "127.0.0.1"
	who := caller.NewFinder(homeSettings()).Find(request)
	testkit.NewCheck(t).True(who.Admin)
}

func TestAnUnreadablePeerIsNobody(t *testing.T) {
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.RemoteAddr = "somewhere"
	who := caller.NewFinder(homeSettings()).Find(request)
	testkit.NewCheck(t).True(!who.Known())
}

func TestMissingSettingsGiveAProblem(t *testing.T) {
	t.Setenv("WHARF_CONFIG", "")
	who := caller.FromRequest(requestFrom("127.0.0.1", "127.0.0.1"))
	testkit.NewCheck(t).Equal("WHARF_CONFIG does not name the settings file (server.json)", who.Problem)
	testkit.NewCheck(t).True(!who.Known())
}

func TestSettingsFromTheFileFindTheAdmin(t *testing.T) {
	path := filepath.Join(t.TempDir(), "server.json")
	testkit.NewCheck(t).NoError(os.WriteFile(path, []byte(`{"admin_from":["127.0.0.1"]}`), 0o600))
	t.Setenv("WHARF_CONFIG", path)
	who := caller.FromRequest(requestFrom("127.0.0.1", "127.0.0.1"))
	testkit.NewCheck(t).True(who.Admin)
}
