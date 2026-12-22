package mirrors

import (
	"encoding/json"
	"time"
)

type MirrorNews struct {
	list    func() (MirrorList, error)
	pause   func(time.Duration)
	last    string
	quiet   time.Duration
	waiting []byte
}

func NewMirrorNews(list func() (MirrorList, error), pause func(time.Duration)) *MirrorNews {
	return &MirrorNews{list: list, pause: pause}
}

func (*MirrorNews) checkEvery() time.Duration {
	return time.Second
}

func (*MirrorNews) heartbeatEvery() time.Duration {
	return 15 * time.Second
}

func (*MirrorNews) heartbeat() string {
	return "event: heartbeat\ndata: \n\n"
}

func (*MirrorNews) event(list string) string {
	return "event: mirrors\ndata: " + list + "\n\n"
}

func (*MirrorNews) Close() error {
	return nil
}

func (news *MirrorNews) Read(target []byte) (int, error) {
	news.fill()
	count := copy(target, news.waiting)
	news.waiting = news.waiting[count:]
	return count, nil
}

func (news *MirrorNews) fill() {
	for len(news.waiting) == 0 {
		news.waiting = []byte(news.next())
	}
}

func (news *MirrorNews) next() string {
	found := news.current()
	if found == news.last {
		return news.stillQuiet()
	}
	news.last = found
	news.quiet = 0
	return news.event(found)
}

func (news *MirrorNews) stillQuiet() string {
	if news.quiet >= news.heartbeatEvery() {
		news.quiet = 0
		return news.heartbeat()
	}
	news.pause(news.checkEvery())
	news.quiet += news.checkEvery()
	return ""
}

func (news *MirrorNews) current() string {
	list, err := news.list()
	if err != nil {
		return news.last
	}
	text, _ := json.Marshal(list)
	return string(text)
}
