package settings

import (
	"cmp"
	"errors"
	"net/http"
	"net/netip"
	"net/textproto"
	"slices"
	"strings"

	"wharf/network"
)

type PeopleSource struct {
	Header  string              `json:"header"`
	Proxies network.AddressList `json:"proxies"`
}

func (PeopleSource) browserStart() string {
	return "sec-"
}

func (PeopleSource) tokenMarks() string {
	return "!#$%&'*+-.^_`|~"
}

func (PeopleSource) badHeader() error {
	return errors.New(`"header" in "people_from" is not the name of a header, such as Tailscale-User-Login`)
}

func (PeopleSource) notAPerson() error {
	return errors.New(`"header" in "people_from" names a header that says nothing about a person, or that every browser can send. Choose the header in which your VPN or sign-in service puts the name`)
}

func (PeopleSource) noProxies() error {
	return errors.New(`"proxies" in "people_from" is empty, so no address may give the names of people`)
}

func (PeopleSource) neverAPerson() []string {
	return []string{
		"accept", "accept-encoding", "accept-language", "authorization", "cache-control",
		"connection", "content-length", "content-type", "cookie", "dnt", "forwarded", "host",
		"expect", "if-modified-since", "if-none-match", "if-range", "keep-alive", "last-event-id",
		"origin", "pragma", "priority", "range", "referer", "save-data", "te", "transfer-encoding",
		"upgrade", "upgrade-insecure-requests", "user-agent", "via", "x-forwarded-for",
		"x-forwarded-host", "x-forwarded-proto", "x-real-ip",
	}
}

func (source PeopleSource) Check() error {
	return cmp.Or(source.checkName(), source.checkPerson(), source.checkProxies())
}

func (source PeopleSource) checkName() error {
	if source.isHeaderName() {
		return nil
	}
	return source.badHeader()
}

func (source PeopleSource) checkPerson() error {
	if source.MayNamePeople() {
		return nil
	}
	return source.notAPerson()
}

func (source PeopleSource) checkProxies() error {
	if len(source.Proxies) > 0 {
		return nil
	}
	return source.noProxies()
}

func (source PeopleSource) MayNamePeople() bool {
	name := strings.ToLower(source.Header)
	return !slices.Contains(source.neverAPerson(), name) && !strings.HasPrefix(name, source.browserStart())
}

func (source PeopleSource) isHeaderName() bool {
	return source.Header != "" && strings.IndexFunc(source.Header, source.isNotTokenLetter) < 0
}

func (source PeopleSource) isNotTokenLetter(letter rune) bool {
	return !strings.ContainsRune(source.tokenMarks(), letter) && !source.isLetterOrDigit(letter)
}

func (PeopleSource) isLetterOrDigit(letter rune) bool {
	return ('a' <= letter && letter <= 'z') || ('A' <= letter && letter <= 'Z') || ('0' <= letter && letter <= '9')
}

func (source PeopleSource) Marks(header http.Header) bool {
	_, present := header[textproto.CanonicalMIMEHeaderKey(source.Header)]
	return present
}

func (source PeopleSource) NameFrom(proxy netip.Addr, header http.Header) string {
	if !source.Proxies.Contains(proxy) {
		return ""
	}
	return source.onlyValue(header.Values(source.Header))
}

func (PeopleSource) onlyValue(values []string) string {
	if len(values) != 1 {
		return ""
	}
	return strings.TrimSpace(values[0])
}
