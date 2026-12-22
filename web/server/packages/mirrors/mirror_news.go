package mirrors

import (
	"encoding/json"
	"time"

	"wharf/live"
)

type MirrorNews struct {
	list func() (MirrorList, error)
	last string
}

func NewMirrorNews(list func() (MirrorList, error), pause func(time.Duration)) *live.Feed {
	news := &MirrorNews{list: list}
	return live.NewFeed(news.current, news.event, pause)
}

func (*MirrorNews) event(list string) string {
	return "event: mirrors\ndata: " + list + "\n\n"
}

func (news *MirrorNews) current() string {
	list, err := news.list()
	if err != nil {
		return news.last
	}
	text, _ := json.Marshal(list)
	news.last = string(text)
	return news.last
}
