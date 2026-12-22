package live_test

import (
	"strings"
	"testing"
	"time"

	"wharf/live"
	"wharf/testkit"
)

type script struct {
	marks  []string
	asked  int
	slow   time.Duration
	paused []time.Duration
}

func (script *script) look() string {
	time.Sleep(script.slow)
	mark := script.marks[min(script.asked, len(script.marks)-1)]
	script.asked++
	return mark
}

func (script *script) pause(wait time.Duration) {
	script.paused = append(script.paused, wait)
}

func (script *script) total() time.Duration {
	total := time.Duration(0)
	for _, wait := range script.paused {
		total += wait
	}
	return total
}

func event(mark string) string {
	return "event: x\ndata: " + mark + "\n\n"
}

func read(feed *live.Feed, size int) string {
	target := make([]byte, size)
	count, _ := feed.Read(target)
	return string(target[:count])
}

func TestTheFirstMarkIsNewsUnlessItWasSeen(t *testing.T) {
	fresh := &script{marks: []string{"a"}}
	testkit.NewCheck(t).Equal(event("a"), read(live.NewFeed(fresh.look, event, fresh.pause), 100))
	seen := &script{marks: []string{"a", "a", "b"}}
	testkit.NewCheck(t).Equal(event("b"), read(live.NewFeed(seen.look, event, seen.pause).After("a"), 100))
	testkit.NewCheck(t).True(seen.total() == 2*time.Second)
}

func TestAQuietFeedSendsAHeartbeat(t *testing.T) {
	quiet := &script{marks: []string{""}}
	feed := live.NewFeed(quiet.look, event, quiet.pause)
	testkit.NewCheck(t).Equal("event: heartbeat\ndata: \n\n", read(feed, 100))
	testkit.NewCheck(t).True(quiet.total() == 15*time.Second)
}

func TestSlowLooksAreFartherApart(t *testing.T) {
	slow := &script{marks: []string{"a", "b"}, slow: 100 * time.Millisecond}
	read(live.NewFeed(slow.look, event, slow.pause).After("a"), 100)
	testkit.NewCheck(t).True(slow.paused[0] >= 2*time.Second && slow.paused[0] <= 15*time.Second)
}

func TestALongEventIsReadInPieces(t *testing.T) {
	long := &script{marks: []string{strings.Repeat("x", 50)}}
	feed := live.NewFeed(long.look, event, long.pause)
	testkit.NewCheck(t).Equal(event(strings.Repeat("x", 50)), read(feed, 10)+read(feed, 100))
}

func TestTheAnswerIsAnEventStream(t *testing.T) {
	quiet := &script{marks: []string{""}}
	answer := live.NewFeed(quiet.look, event, quiet.pause).Answer()
	testkit.NewCheck(t).Equal("text/event-stream", answer.Header.Get("Content-Type"))
	testkit.NewCheck(t).True(answer.ContentLength == -1)
	testkit.NewCheck(t).NoError(answer.Body.Close())
}
