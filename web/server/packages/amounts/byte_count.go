package amounts

import "wharf/problem"

type ByteCount struct{}

func (count ByteCount) Of(given int64) (uint64, error) {
	return uint64(max(given, 0)), count.problemOf(given)
}

func (count ByteCount) Optional(given *int64) (*uint64, error) {
	return count.copied(given), count.problemOf(count.plain(given))
}

func (ByteCount) copied(given *int64) *uint64 {
	if given == nil {
		return nil
	}
	found := uint64(max(*given, 0))
	return &found
}

func (ByteCount) plain(given *int64) int64 {
	if given == nil {
		return 0
	}
	return *given
}

func (ByteCount) problemOf(given int64) error {
	if given < 0 {
		return problem.Messages{}.NegativeBytes()
	}
	return nil
}
