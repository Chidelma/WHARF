package computer_test

import (
	"errors"
	"os"
	"path/filepath"
	"testing"
	"time"

	"wharf/computer"
	"wharf/problem"
	"wharf/testkit"
)

func takeFive(t *testing.T, attempts computer.Attempts) {
	for range 5 {
		testkit.NewCheck(t).NoError(attempts.Take("phone"))
	}
}

func isFull(err error) bool {
	var many *problem.TooMany
	return errors.As(err, &many)
}

func TestTheSixthTryWaitsOneMinute(t *testing.T) {
	held := newClock()
	attempts := computer.NewAttempts(t.TempDir(), held.now)
	takeFive(t, attempts)
	testkit.NewCheck(t).True(isFull(attempts.Take("phone")))
	testkit.NewCheck(t).NoError(attempts.Take("laptop"))
	held.at = held.at.Add(time.Minute)
	testkit.NewCheck(t).NoError(attempts.Take("phone"))
}

func TestClearingForgetsTheTries(t *testing.T) {
	attempts := computer.NewAttempts(t.TempDir(), newClock().now)
	takeFive(t, attempts)
	testkit.NewCheck(t).NoError(attempts.Clear("phone"))
	testkit.NewCheck(t).NoError(attempts.Take("phone"))
}

func TestTriesThatCannotBeCountedAreAnError(t *testing.T) {
	err := computer.NewAttempts(filepath.Join(os.DevNull, "no"), newClock().now).Take("phone")
	testkit.NewCheck(t).True(err != nil)
}
