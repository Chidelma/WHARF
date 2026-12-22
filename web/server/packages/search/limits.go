package search

import "time"

type Limits struct {
	Hits    int
	Scanned uint64
	Time    time.Duration
	Report  time.Duration
}

func UsualLimits() Limits {
	return Limits{Hits: 1000, Scanned: 500000, Time: 30 * time.Second, Report: 500 * time.Millisecond}
}
