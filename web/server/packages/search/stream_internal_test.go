package search

import (
	"io"
	"testing"
	"time"

	"wharf/testkit"
)

func TestAnEventThatCannotBeWrittenFails(t *testing.T) {
	testkit.NewCheck(t).True((Stream{}).event(io.Discard, "found", make(chan int)) != nil)
}

func TestRecentStopsReadingWhenItsTimeIsUp(t *testing.T) {
	walk := NewRecentWalk()
	walk.started = time.Now().Add(-time.Hour)
	testkit.NewCheck(t).True(walk.left() == 0)
}
