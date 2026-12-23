package computer

import (
	"cmp"
	"path/filepath"
	"time"

	"wharf/problem"
)

type Attempts struct {
	ledger Ledger[Attempt]
	now    func() time.Time
}

func NewAttempts(folder string, now func() time.Time) Attempts {
	forgotten := func(attempt Attempt) bool { return now().Unix()-attempt.Last >= Attempts{}.pauseSeconds() }
	path := filepath.Join(folder, Attempts{}.fileName())
	return Attempts{ledger: NewLedger(path, forgotten), now: now}
}

func (Attempts) fileName() string {
	return "computer-attempts.json"
}

func (Attempts) pauseSeconds() int64 {
	return 60
}

func (Attempts) mostMisses() int {
	return 5
}

func (attempts Attempts) Take(source string) error {
	full := false
	err := attempts.ledger.Change(func(kept map[string]Attempt) { full = attempts.count(kept, source) })
	return cmp.Or(err, attempts.verdict(full))
}

func (attempts Attempts) Clear(source string) error {
	return attempts.ledger.Change(func(kept map[string]Attempt) { delete(kept, source) })
}

func (attempts Attempts) count(kept map[string]Attempt, source string) bool {
	entry := kept[source]
	if entry.Misses >= attempts.mostMisses() {
		return true
	}
	kept[source] = Attempt{Misses: entry.Misses + 1, Last: attempts.now().Unix()}
	return false
}

func (Attempts) verdict(full bool) error {
	if full {
		return problem.Messages{}.TooManyAttempts()
	}
	return nil
}
