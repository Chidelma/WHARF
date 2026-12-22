package apps

import (
	"log"
	"maps"
	"path/filepath"

	"wharf/accounts"
	"wharf/changes"
)

type RefusalBook struct {
	path string
}

func (RefusalBook) fileName() string {
	return "app_refusals.json"
}

func NewRefusalBook(folder string) RefusalBook {
	return RefusalBook{path: filepath.Join(folder, RefusalBook{}.fileName())}
}

func (book RefusalBook) Note(app string, refusal Refusal) {
	book.change(func(refusals map[string]Refusal) {
		refusals[app] = refusal
	})
}

func (book RefusalBook) Forget(app string) {
	book.change(func(refusals map[string]Refusal) {
		maps.DeleteFunc(refusals, func(name string, _ Refusal) bool {
			return name == app
		})
	})
}

func (book RefusalBook) Last(app string) *Refusal {
	refusal, found := book.all()[app]
	return book.kept(refusal, found)
}

func (RefusalBook) kept(refusal Refusal, found bool) *Refusal {
	if !found {
		return nil
	}
	return &refusal
}

func (book RefusalBook) all() map[string]Refusal {
	refusals := map[string]Refusal{}
	book.report(accounts.NewPrivateFile(book.path).Read(&refusals))
	return refusals
}

func (book RefusalBook) change(work func(map[string]Refusal)) {
	book.report(changes.LocalLock{}.For(book.path).Hold(func() error {
		refusals := book.all()
		work(refusals)
		return accounts.NewPrivateFile(book.path).Write(refusals)
	}))
}

func (RefusalBook) report(err error) {
	if err != nil {
		log.Printf("cannot keep the refused addresses: %v", err)
	}
}
