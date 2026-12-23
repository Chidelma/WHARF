package computer

import (
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"path/filepath"
	"time"
)

type Sessions struct {
	ledger Ledger[int64]
	now    func() time.Time
}

func NewSessions(folder string, now func() time.Time) Sessions {
	ended := func(endsAt int64) bool { return endsAt <= now().Unix() }
	path := filepath.Join(folder, Sessions{}.fileName())
	return Sessions{ledger: NewLedger(path, ended), now: now}
}

func (Sessions) fileName() string {
	return "computer-sessions.json"
}

func (Sessions) Lifetime() time.Duration {
	return 12 * time.Hour
}

func (sessions Sessions) Start() (string, error) {
	token := sessions.fresh()
	endsAt := sessions.now().Add(sessions.Lifetime()).Unix()
	err := sessions.ledger.Change(func(kept map[string]int64) { kept[sessions.fingerprint(token)] = endsAt })
	return token, err
}

func (sessions Sessions) Knows(token string) bool {
	_, found := sessions.ledger.Read()[sessions.fingerprint(token)]
	return found
}

func (sessions Sessions) End(token string) error {
	return sessions.ledger.Change(func(kept map[string]int64) { delete(kept, sessions.fingerprint(token)) })
}

func (Sessions) fresh() string {
	random := make([]byte, sha256.Size)
	_, _ = rand.Read(random)
	return hex.EncodeToString(random)
}

func (Sessions) fingerprint(token string) string {
	digest := sha256.Sum256([]byte(token))
	return hex.EncodeToString(digest[:])
}
