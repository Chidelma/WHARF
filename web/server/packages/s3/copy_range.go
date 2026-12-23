package s3

import (
	"errors"
	"net/http"
	"slices"
	"strconv"
	"strings"
)

type CopyRange struct {
	First int64
	Last  int64
}

func (CopyRange) header() string {
	return "X-Amz-Copy-Source-Range"
}

func (span CopyRange) Read(headers http.Header, size int64) (CopyRange, error) {
	return span.asked(headers.Get(span.header()), size)
}

func (span CopyRange) Length() int64 {
	return span.Last - span.First + 1
}

func (span CopyRange) asked(text string, size int64) (CopyRange, error) {
	if text == "" {
		return CopyRange{First: 0, Last: size - 1}, nil
	}
	return span.parsed(text, size)
}

func (span CopyRange) parsed(text string, size int64) (CopyRange, error) {
	window, found := strings.CutPrefix(text, "bytes=")
	first, last, both := strings.Cut(window, "-")
	low, lowErr := strconv.ParseInt(first, 10, 64)
	high, highErr := strconv.ParseInt(last, 10, 64)
	broken := []bool{!found, !both, lowErr != nil, highErr != nil, low < 0, low > high}
	return CopyRange{First: low, Last: high}, errors.Join(
		Verdict{}.Refuse(slices.Contains(broken, true), Faults{}.BadCopyRange()),
		Verdict{}.Refuse(high >= size, Faults{}.RangePastEnd()),
	)
}
