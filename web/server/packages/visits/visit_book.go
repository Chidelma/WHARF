package visits

import (
	"log"
	"maps"
	"net/http"
	"net/netip"
	"path/filepath"
	"slices"
	"strings"

	"wharf/accounts"
	"wharf/changes"
	"wharf/settings"
)

type VisitBook struct {
	path string
}

func (VisitBook) fileName() string {
	return "last_visit.json"
}

func (VisitBook) mostHeaders() int {
	return 30
}

func (VisitBook) addedByTools() []string {
	return []string{"x-forwarded-port", "x-forwarded-prefix"}
}

func (VisitBook) toolStarts() []string {
	return []string{"x-yckr-", "yckr-"}
}

func NewVisitBook(folder string) VisitBook {
	return VisitBook{path: filepath.Join(folder, VisitBook{}.fileName())}
}

func (book VisitBook) Note(address netip.Addr, header http.Header, at int64) {
	visit := Visit{Address: address.String(), At: at, Headers: book.seen(header)}
	book.keep(address.IsValid(), visit)
}

func (book VisitBook) Last() *Visit {
	visit := Visit{}
	err := accounts.NewPrivateFile(book.path).Read(&visit)
	return book.found(visit, err)
}

func (VisitBook) found(visit Visit, err error) *Visit {
	if err != nil || visit.Address == "" {
		return nil
	}
	return &visit
}

func (book VisitBook) keep(addressed bool, visit Visit) {
	if addressed && len(visit.Headers) > 0 && !book.isKept(visit) {
		book.write(visit)
	}
}

func (book VisitBook) isKept(visit Visit) bool {
	kept := book.Last()
	return kept != nil && kept.Covers(visit)
}

func (book VisitBook) write(visit Visit) {
	err := changes.LocalLock{}.For(book.path).Hold(func() error {
		return accounts.NewPrivateFile(book.path).Write(visit)
	})
	book.report(err)
}

func (VisitBook) report(err error) {
	if err != nil {
		log.Printf("cannot note the last visit: %v", err)
	}
}

func (book VisitBook) seen(header http.Header) []SeenHeader {
	found := []SeenHeader{}
	for _, name := range slices.Sorted(maps.Keys(header)) {
		found = append(found, book.shown(name, book.kept(name, header[name]))...)
	}
	return found[:min(len(found), book.mostHeaders())]
}

func (book VisitBook) kept(name string, values []string) []string {
	if book.mayNamePeople(strings.ToLower(name)) {
		return values
	}
	return nil
}

func (book VisitBook) mayNamePeople(name string) bool {
	source := settings.PeopleSource{Header: name}
	return source.MayNamePeople() && !book.isAddedByTools(name)
}

func (book VisitBook) isAddedByTools(name string) bool {
	starts := slices.ContainsFunc(book.toolStarts(), func(start string) bool {
		return strings.HasPrefix(name, start)
	})
	return starts || slices.Contains(book.addedByTools(), name)
}

func (VisitBook) shown(name string, values []string) []SeenHeader {
	found := []SeenHeader{}
	for _, value := range values {
		found = append(found, NewSeenHeader(name, value))
	}
	return found
}
