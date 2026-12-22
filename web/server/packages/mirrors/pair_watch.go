package mirrors

import (
	"context"
	"time"
)

type pairWatch struct {
	book  PairBook
	pair  Pair
	every time.Duration
}

func (watch pairWatch) start(waiting context.Context) (context.Context, context.CancelFunc) {
	going, stop := context.WithCancel(waiting)
	go watch.stopWhenRemoved(going, stop)
	return going, stop
}

func (watch pairWatch) stopWhenRemoved(going context.Context, stop context.CancelFunc) {
	defer stop()
	for going.Err() == nil && !watch.removed() {
		watch.wait(going)
	}
}

func (watch pairWatch) wait(going context.Context) {
	select {
	case <-going.Done():
	case <-time.After(watch.every):
	}
}

func (watch pairWatch) removed() bool {
	_, same, err := watch.book.current(watch.pair)
	return err == nil && !same
}
