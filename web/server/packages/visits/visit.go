package visits

import "slices"

type Visit struct {
	Address string       `json:"address"`
	At      int64        `json:"at"`
	Headers []SeenHeader `json:"headers"`
}

func (Visit) freshSeconds() int64 {
	return 60
}

func (visit Visit) Covers(later Visit) bool {
	recent := later.At-visit.At < visit.freshSeconds()
	return recent && visit.Address == later.Address && slices.Equal(visit.Headers, later.Headers)
}
