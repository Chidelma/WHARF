package caller_test

import (
	"net/http"
	"net/http/httptest"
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

func TestANamedAdminIsCalledByName(t *testing.T) {
	testkit.NewCheck(t).Equal("Ada", caller.Who{Name: "Ada", Admin: true}.User())
}

func TestTheProxyAddressIsTheLastHop(t *testing.T) {
	request := httptest.NewRequest(http.MethodGet, "/", nil)
	request.Header.Set("X-Forwarded-For", "203.0.113.5, 100.64.0.2")
	address := caller.NewFinder(settings.ServerSettings{}).ProxyAddress(request)
	testkit.NewCheck(t).Equal("100.64.0.2", address.String())
}

func TestTheSourceAndTheNetworkNameOfAVisit(t *testing.T) {
	finder := caller.NewFinder(homeSettings())
	request := requestFrom("127.0.0.1", "127.0.0.1")
	request.Header.Set("Tailscale-User-Login", "ada@example.com")
	testkit.NewCheck(t).Equal("127.0.0.1", finder.Source(request))
	testkit.NewCheck(t).Equal("ada@example.com", finder.NetworkName(request))
}
