package s3

import "time"

type IsoTime struct{}

func (IsoTime) layout() string {
	return "2006-01-02T15:04:05"
}

func (iso IsoTime) Of(at time.Time) string {
	return at.UTC().Format(iso.layout()) + ".000Z"
}
