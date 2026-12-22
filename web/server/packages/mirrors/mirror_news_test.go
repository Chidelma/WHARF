package mirrors_test

import (
	"errors"
	"io"
	"testing"
	"time"

	"wharf/mirrors"
	"wharf/testkit"
)

type fakeList struct {
	answers []func() (mirrors.MirrorList, error)
	asked   int
	paused  time.Duration
}

func (fake *fakeList) list() (mirrors.MirrorList, error) {
	index := min(fake.asked, len(fake.answers)-1)
	fake.asked++
	return fake.answers[index]()
}

func (fake *fakeList) pause(wait time.Duration) {
	fake.paused += wait
}

func listOf(ids ...string) func() (mirrors.MirrorList, error) {
	views := []mirrors.MirrorView{}
	for _, id := range ids {
		views = append(views, mirrors.MirrorView{Id: id})
	}
	return func() (mirrors.MirrorList, error) { return mirrors.MirrorList{Mirrors: views}, nil }
}

func brokenList() (mirrors.MirrorList, error) {
	return mirrors.MirrorList{}, errors.New("broken")
}

func read(news io.Reader, size int) string {
	target := make([]byte, size)
	count, _ := news.Read(target)
	return string(target[:count])
}

func TestTheFirstNewsIsTheList(t *testing.T) {
	fake := &fakeList{answers: []func() (mirrors.MirrorList, error){listOf()}}
	news := mirrors.NewMirrorNews(fake.list, fake.pause)
	testkit.NewCheck(t).Equal("event: mirrors\ndata: {\"mirrors\":[]}\n\n", read(news, 500))
	testkit.NewCheck(t).NoError(news.Close())
}

func TestQuietNewsSendsAHeartbeat(t *testing.T) {
	fake := &fakeList{answers: []func() (mirrors.MirrorList, error){listOf()}}
	news := mirrors.NewMirrorNews(fake.list, fake.pause)
	read(news, 500)
	testkit.NewCheck(t).Equal("event: heartbeat\ndata: \n\n", read(news, 500))
	testkit.NewCheck(t).True(fake.paused == 15*time.Second)
}

func TestAChangeIsNewsAndABrokenReadIsNot(t *testing.T) {
	fake := &fakeList{answers: []func() (mirrors.MirrorList, error){listOf(), brokenList, listOf("pair-1")}}
	news := mirrors.NewMirrorNews(fake.list, fake.pause)
	read(news, 500)
	first := read(news, 20)
	testkit.NewCheck(t).Equal("event: mirrors\ndata:", first)
	testkit.NewCheck(t).True(len(read(news, 5)) == 5 && fake.paused == time.Second)
}
