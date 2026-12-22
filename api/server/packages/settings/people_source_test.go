package settings_test

import (
	"net/http"
	"net/netip"
	"os"
	"path/filepath"
	"testing"

	"wharf/network"
	"wharf/settings"
	"wharf/testkit"
)

func loopbackSource(header string) settings.PeopleSource {
	loopback, _ := network.ParseAddressRange("127.0.0.1")
	return settings.PeopleSource{Header: header, Proxies: network.AddressList{loopback}}
}

func TestTheVpnHeaderIsAccepted(t *testing.T) {
	testkit.NewCheck(t).NoError(loopbackSource("Tailscale-User-Login").Check())
}

func TestABrowserHeaderIsRefused(t *testing.T) {
	err := loopbackSource("Sec-Fetch-Site").Check()
	testkit.NewCheck(t).Equal(`"header" in "people_from" names a header that says nothing about a person, or that every browser can send. Choose the header in which your VPN or sign-in service puts the name`, err.Error())
}

func TestTheCookieHeaderIsRefused(t *testing.T) {
	testkit.NewCheck(t).True(!loopbackSource("Cookie").MayNamePeople())
}

func TestANameWithASpaceIsNotAHeader(t *testing.T) {
	err := loopbackSource("User Login").Check()
	testkit.NewCheck(t).Equal(`"header" in "people_from" is not the name of a header, such as Tailscale-User-Login`, err.Error())
}

func TestNoProxiesIsRefused(t *testing.T) {
	err := settings.PeopleSource{Header: "Tailscale-User-Login"}.Check()
	testkit.NewCheck(t).Equal(`"proxies" in "people_from" is empty, so no address may give the names of people`, err.Error())
}

func TestTheNameComesFromAListedProxy(t *testing.T) {
	header := http.Header{"Tailscale-User-Login": {" ada@example.test "}}
	name := loopbackSource("Tailscale-User-Login").NameFrom(netip.MustParseAddr("127.0.0.1"), header)
	testkit.NewCheck(t).Equal("ada@example.test", name)
}

func TestAnUnlistedProxyGivesNoName(t *testing.T) {
	header := http.Header{"Tailscale-User-Login": {"ada@example.test"}}
	name := loopbackSource("Tailscale-User-Login").NameFrom(netip.MustParseAddr("192.168.8.9"), header)
	testkit.NewCheck(t).Equal("", name)
}

func TestTwoNamesGiveNoName(t *testing.T) {
	header := http.Header{"Tailscale-User-Login": {"ada@example.test", "bob@example.test"}}
	name := loopbackSource("Tailscale-User-Login").NameFrom(netip.MustParseAddr("127.0.0.1"), header)
	testkit.NewCheck(t).Equal("", name)
}

func TestTheHeaderMarksARequest(t *testing.T) {
	header := http.Header{}
	header.Set("tailscale-user-login", "ada@example.test")
	testkit.NewCheck(t).True(loopbackSource("Tailscale-User-Login").Marks(header))
}

func writeSettings(t *testing.T, text string) string {
	path := filepath.Join(t.TempDir(), "server.json")
	testkit.NewCheck(t).NoError(os.WriteFile(path, []byte(text), 0o600))
	return path
}

func TestSettingsLoadFromTheFile(t *testing.T) {
	check := testkit.NewCheck(t)
	path := writeSettings(t, `{"admin_from":["127.0.0.1"],"people_from":{"header":"Tailscale-User-Login","proxies":["127.0.0.1"]},"shared_drives":[]}`)
	found, err := settings.Load(path)
	check.NoError(err)
	check.True(found.AdminFrom.Contains(netip.MustParseAddr("127.0.0.1")))
	check.Equal("Tailscale-User-Login", found.PeopleFrom.Header)
}

func TestSettingsWithoutPeopleLoad(t *testing.T) {
	found, err := settings.Load(writeSettings(t, `{"admin_from":[]}`))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(found.PeopleFrom == nil)
}

func TestABadPeopleHeaderStopsTheLoad(t *testing.T) {
	_, err := settings.Load(writeSettings(t, `{"people_from":{"header":"Cookie","proxies":["127.0.0.1"]}}`))
	testkit.NewCheck(t).True(err != nil)
}

func TestBrokenJsonStopsTheLoad(t *testing.T) {
	_, err := settings.Load(writeSettings(t, `{"admin_from":`))
	testkit.NewCheck(t).True(err != nil)
}

func TestAMissingFileStopsTheLoad(t *testing.T) {
	_, err := settings.Load(filepath.Join(t.TempDir(), "none.json"))
	testkit.NewCheck(t).True(err != nil)
}

func TestNoSettingsNameStopsTheLoad(t *testing.T) {
	t.Setenv("WHARF_CONFIG", "")
	_, err := settings.FromEnvironment()
	testkit.NewCheck(t).Equal("WHARF_CONFIG does not name the settings file (server.json)", err.Error())
}

func TestTheSettingsNameIsRead(t *testing.T) {
	t.Setenv("WHARF_CONFIG", writeSettings(t, `{"admin_from":["::1"]}`))
	found, err := settings.FromEnvironment()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(found.AdminFrom.Contains(netip.MustParseAddr("::1")))
}
