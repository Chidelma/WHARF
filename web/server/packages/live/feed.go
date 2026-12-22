package live

import (
	"net/http"
	"time"
)

type Feed struct {
	look    func() string
	event   func(string) string
	pause   func(time.Duration)
	last    string
	quiet   time.Duration
	waiting []byte
}

func NewFeed(look func() string, event func(string) string, pause func(time.Duration)) *Feed {
	return &Feed{look: look, event: event, pause: pause}
}

func (feed *Feed) After(seen string) *Feed {
	feed.last = seen
	return feed
}

func (feed *Feed) Answer() *http.Response {
	headers := http.Header{"Content-Type": {"text/event-stream"}, "Cache-Control": {"no-cache"}}
	return &http.Response{StatusCode: http.StatusOK, Header: headers, Body: feed, ContentLength: -1}
}

func (*Feed) shortestPause() time.Duration {
	return time.Second
}

func (*Feed) heartbeatEvery() time.Duration {
	return 15 * time.Second
}

func (*Feed) restForWork() time.Duration {
	return 20
}

func (*Feed) heartbeat() string {
	return "event: heartbeat\ndata: \n\n"
}

func (*Feed) Close() error {
	return nil
}

func (feed *Feed) Read(target []byte) (int, error) {
	feed.fill()
	count := copy(target, feed.waiting)
	feed.waiting = feed.waiting[count:]
	return count, nil
}

func (feed *Feed) fill() {
	for len(feed.waiting) == 0 {
		feed.waiting = []byte(feed.next())
	}
}

func (feed *Feed) next() string {
	started := time.Now()
	found := feed.look()
	if found == feed.last {
		return feed.stillQuiet(feed.pauseAfter(time.Since(started)))
	}
	feed.last = found
	feed.quiet = 0
	return feed.event(found)
}

func (feed *Feed) pauseAfter(work time.Duration) time.Duration {
	return min(max(feed.shortestPause(), work*feed.restForWork()), feed.heartbeatEvery())
}

func (feed *Feed) stillQuiet(wait time.Duration) string {
	if feed.quiet >= feed.heartbeatEvery() {
		feed.quiet = 0
		return feed.heartbeat()
	}
	feed.pause(wait)
	feed.quiet += wait
	return ""
}
