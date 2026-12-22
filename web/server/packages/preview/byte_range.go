package preview

import (
	"fmt"
	"strconv"
	"strings"
)

type ByteRange struct {
	From   uint64
	Length uint64
	Size   uint64
	Asked  bool
}

func (ByteRange) unit() string {
	return "bytes="
}

func (ranges ByteRange) Of(header string, size uint64) ByteRange {
	first, last, found := ranges.parts(header)
	if !found {
		return ranges.whole(size)
	}
	return ranges.between(first, last, size)
}

func (ranges ByteRange) ContentRange() string {
	return fmt.Sprintf("bytes %d-%d/%d", ranges.From, ranges.From+ranges.Length-1, ranges.Size)
}

func (ranges ByteRange) parts(header string) (string, string, bool) {
	rest, hasUnit := strings.CutPrefix(header, ranges.unit())
	first, last, hasDash := strings.Cut(rest, "-")
	return first, last, hasUnit && hasDash
}

func (ByteRange) whole(size uint64) ByteRange {
	return ByteRange{Length: size, Size: size}
}

func (ranges ByteRange) between(first string, last string, size uint64) ByteRange {
	if first == "" {
		return ranges.ending(last, size)
	}
	return ranges.starting(first, last, size)
}

func (ranges ByteRange) ending(count string, size uint64) ByteRange {
	wanted, err := strconv.ParseUint(count, 10, 64)
	if err != nil {
		return ranges.whole(size)
	}
	return ranges.asked(size-min(wanted, size), size, size)
}

func (ranges ByteRange) starting(first string, last string, size uint64) ByteRange {
	from, err := strconv.ParseUint(first, 10, 64)
	if err != nil {
		return ranges.whole(size)
	}
	return ranges.asked(from, ranges.end(last, size), size)
}

func (ByteRange) end(last string, size uint64) uint64 {
	number, err := strconv.ParseUint(last, 10, 64)
	if last == "" {
		return size
	}
	if err != nil {
		return 0
	}
	return min(number, size-min(size, 1)) + min(size, 1)
}

func (ranges ByteRange) asked(from uint64, end uint64, size uint64) ByteRange {
	if from >= end {
		return ranges.whole(size)
	}
	return ByteRange{From: from, Length: end - from, Size: size, Asked: true}
}
