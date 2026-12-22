package visits_test

import (
	"net/http"
	"net/netip"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"wharf/testkit"
	"wharf/visits"
)

func proxy() netip.Addr {
	return netip.MustParseAddr("127.0.0.1")
}

func TestAVisitKeepsTheHeadersThatMayNameAPerson(t *testing.T) {
	book := visits.NewVisitBook(t.TempDir())
	header := http.Header{}
	header.Set("Tailscale-User-Login", "ada@example.test")
	header.Set("User-Agent", "browser")
	header.Set("Sec-Fetch-Site", "none")
	header.Set("X-Forwarded-Port", "443")
	header.Set("X-Yckr-Request-Id", "1")
	header.Set("Yckr-Request-Method", "GET")
	book.Note(proxy(), header, 100)
	visit := book.Last()
	testkit.NewCheck(t).Equal("127.0.0.1", visit.Address)
	testkit.NewCheck(t).True(visit.At == 100 && len(visit.Headers) == 1)
	testkit.NewCheck(t).Equal("tailscale-user-login", visit.Headers[0].Name)
	testkit.NewCheck(t).Equal("ada@example.test", visit.Headers[0].Value)
}

func TestSecretsAndOddValuesAreHidden(t *testing.T) {
	hidden := "(hidden, because it looks like a secret)"
	testkit.NewCheck(t).Equal(hidden, visits.NewSeenHeader("X-Api-Token", "abc").Value)
	testkit.NewCheck(t).Equal(hidden, visits.NewSeenHeader("X-User", strings.Repeat("a", 101)).Value)
	testkit.NewCheck(t).Equal(hidden, visits.NewSeenHeader("X-User", "né").Value)
	testkit.NewCheck(t).Equal(hidden, visits.NewSeenHeader("X-User", "a\x01").Value)
	testkit.NewCheck(t).Equal("a\tb", visits.NewSeenHeader("X-User", "a\tb").Value)
}

func TestAtMostThirtyHeadersAreKept(t *testing.T) {
	book := visits.NewVisitBook(t.TempDir())
	header := http.Header{}
	for number := range 40 {
		header.Set("X-Person-"+strconv.Itoa(number), "a")
	}
	book.Note(proxy(), header, 1)
	testkit.NewCheck(t).True(len(book.Last().Headers) == 30)
}

func TestAVisitWithNothingToShowIsNotNoted(t *testing.T) {
	book := visits.NewVisitBook(t.TempDir())
	book.Note(proxy(), http.Header{"User-Agent": []string{"browser"}}, 1)
	book.Note(netip.Addr{}, http.Header{"X-User": []string{"a"}}, 1)
	testkit.NewCheck(t).True(book.Last() == nil)
}

func TestTheSameVisitIsWrittenAgainOnlyAfterAMinute(t *testing.T) {
	book := visits.NewVisitBook(t.TempDir())
	header := http.Header{"X-User": []string{"a"}}
	book.Note(proxy(), header, 100)
	book.Note(proxy(), header, 130)
	testkit.NewCheck(t).True(book.Last().At == 100)
	book.Note(proxy(), header, 200)
	testkit.NewCheck(t).True(book.Last().At == 200)
}

func TestAFileThatCannotBeReadOrWrittenIsNoVisit(t *testing.T) {
	folder := t.TempDir()
	testkit.NewCheck(t).NoError(os.WriteFile(filepath.Join(folder, "last_visit.json"), []byte("{"), 0o600))
	testkit.NewCheck(t).True(visits.NewVisitBook(folder).Last() == nil)
	blocked := filepath.Join(folder, "file")
	testkit.NewCheck(t).NoError(os.WriteFile(blocked, []byte("x"), 0o600))
	book := visits.NewVisitBook(blocked)
	book.Note(proxy(), http.Header{"X-User": []string{"a"}}, 1)
	testkit.NewCheck(t).True(book.Last() == nil)
}
