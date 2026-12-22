package places

import (
	"crypto/sha256"
	"encoding/json"
	"time"

	"wharf/browse"
	"wharf/containers"
	"wharf/live"
)

type FolderNews struct {
	open func() (Places, error)
	path string
}

func NewFolderNews(open func() (Places, error), path string) FolderNews {
	return FolderNews{open: open, path: path}
}

func (news FolderNews) Feed(visitor Visitor, id string, pause func(time.Duration)) (*live.Feed, error) {
	found, err := news.open()
	if err != nil {
		return nil, err
	}
	if found.buckets.Owns(id) {
		return news.quiet(pause), nil
	}
	return news.folder(found, visitor, id, pause)
}

func (news FolderNews) folder(found Places, visitor Visitor, id string, pause func(time.Duration)) (*live.Feed, error) {
	view, err := found.Items(visitor, id, news.path)
	if err != nil {
		return nil, err
	}
	if news.inArchive(found, visitor, id) {
		return news.quiet(pause), nil
	}
	look := func() string { return news.look(visitor, id) }
	return live.NewFeed(look, news.event, pause).After(news.markOf(view, nil)), nil
}

func (news FolderNews) inArchive(found Places, visitor Visitor, id string) bool {
	spot, err := found.Spots().Find(visitor, id, news.path)
	if err != nil {
		return false
	}
	_, inside, _ := containers.PlaceFinder{}.Find(spot.Root, spot.Path())
	return inside
}

func (news FolderNews) quiet(pause func(time.Duration)) *live.Feed {
	return live.NewFeed(func() string { return "" }, news.event, pause)
}

func (news FolderNews) look(visitor Visitor, id string) string {
	found, err := news.open()
	if err != nil {
		return news.markOf(browse.FolderView{}, err)
	}
	return news.markOf(found.Items(visitor, id, news.path))
}

func (FolderNews) markOf(view browse.FolderView, err error) string {
	if err != nil {
		return err.Error()
	}
	text, _ := json.Marshal(view)
	sum := sha256.Sum256(text)
	return string(sum[:])
}

func (news FolderNews) event(string) string {
	text, _ := json.Marshal(map[string]string{"path": news.path})
	return "event: changed\ndata: " + string(text) + "\n\n"
}
