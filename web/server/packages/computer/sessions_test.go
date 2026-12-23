package computer_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/computer"
	"wharf/testkit"
)

type clock struct {
	at time.Time
}

func (held *clock) now() time.Time {
	return held.at
}

func newClock() *clock {
	return &clock{at: time.Unix(1_000_000, 0)}
}

func started(t *testing.T, sessions computer.Sessions) string {
	token, err := sessions.Start()
	testkit.NewCheck(t).NoError(err)
	return token
}

func TestASessionIsKnownUntilItIsEnded(t *testing.T) {
	sessions := computer.NewSessions(t.TempDir(), newClock().now)
	token := started(t, sessions)
	testkit.NewCheck(t).True(len(token) == 64 && sessions.Knows(token) && !sessions.Knows("made up"))
	testkit.NewCheck(t).NoError(sessions.End(token))
	testkit.NewCheck(t).True(!sessions.Knows(token))
}

func TestASessionEndsAfterTwelveHours(t *testing.T) {
	held := newClock()
	sessions := computer.NewSessions(t.TempDir(), held.now)
	token := started(t, sessions)
	held.at = held.at.Add(12*time.Hour - time.Second)
	testkit.NewCheck(t).True(sessions.Knows(token))
	held.at = held.at.Add(time.Second)
	testkit.NewCheck(t).True(!sessions.Knows(token))
}

func TestTheFileDoesNotHoldTheToken(t *testing.T) {
	folder := t.TempDir()
	token := started(t, computer.NewSessions(folder, newClock().now))
	text, err := os.ReadFile(filepath.Join(folder, "computer-sessions.json"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(text) > 0 && !strings.Contains(string(text), token))
}

func TestASessionThatCannotBeSavedIsAnError(t *testing.T) {
	_, err := computer.NewSessions(filepath.Join(os.DevNull, "no"), newClock().now).Start()
	testkit.NewCheck(t).True(err != nil)
}
