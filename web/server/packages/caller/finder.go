package caller

import (
	"net"
	"net/http"
	"net/netip"
	"strings"

	"wharf/settings"
)

type Finder struct {
	settings settings.ServerSettings
}

func (Finder) realAddressHeader() string {
	return "X-Real-Ip"
}

func (Finder) forwardedForHeader() string {
	return "X-Forwarded-For"
}

func (Finder) hopSeparator() string {
	return ","
}

func NewFinder(found settings.ServerSettings) Finder {
	return Finder{settings: found}
}

func (finder Finder) Find(request *http.Request) Who {
	client := finder.clientAddress(request)
	hops := finder.hops(request)
	admin := finder.isAdmin(client, hops, request.Header)
	name := finder.nameFrom(finder.lastHop(hops, client), request.Header)
	return finder.whoOf(admin, name)
}

func (finder Finder) ProxyAddress(request *http.Request) netip.Addr {
	return finder.lastHop(finder.hops(request), finder.clientAddress(request))
}

func (finder Finder) Source(request *http.Request) string {
	return finder.clientAddress(request).String()
}

func (finder Finder) NetworkName(request *http.Request) string {
	return finder.nameFrom(finder.ProxyAddress(request), request.Header)
}

func (Finder) whoOf(admin bool, name string) Who {
	if admin {
		return Who{Admin: true}
	}
	return Who{Name: name}
}

func (finder Finder) isAdmin(client netip.Addr, hops []string, header http.Header) bool {
	direct := len(hops) == 1 && !finder.namedByProxy(header)
	return direct && client.IsValid() && finder.settings.AdminFrom.Contains(client)
}

func (finder Finder) namedByProxy(header http.Header) bool {
	people := finder.settings.PeopleFrom
	return people != nil && people.Marks(header)
}

func (finder Finder) nameFrom(proxy netip.Addr, header http.Header) string {
	people := finder.settings.PeopleFrom
	if people == nil {
		return ""
	}
	return people.NameFrom(proxy, header)
}

func (finder Finder) clientAddress(request *http.Request) netip.Addr {
	if address, ok := finder.parseAddress(request.Header.Get(finder.realAddressHeader())); ok {
		return address
	}
	return finder.peerAddress(request.RemoteAddr)
}

func (finder Finder) peerAddress(remote string) netip.Addr {
	host, _, err := net.SplitHostPort(remote)
	if err != nil {
		host = remote
	}
	address, _ := finder.parseAddress(host)
	return address
}

func (finder Finder) hops(request *http.Request) []string {
	separator := finder.hopSeparator()
	return strings.Split(strings.Join(request.Header.Values(finder.forwardedForHeader()), separator), separator)
}

func (finder Finder) lastHop(hops []string, client netip.Addr) netip.Addr {
	if address, ok := finder.parseAddress(hops[len(hops)-1]); ok {
		return address
	}
	return client
}

func (Finder) parseAddress(text string) (netip.Addr, bool) {
	address, err := netip.ParseAddr(strings.TrimSpace(text))
	if err != nil {
		return netip.Addr{}, false
	}
	return address.Unmap(), true
}
