package search

import (
	"errors"
	"net/url"
	"strconv"

	"wharf/problem"
)

type QueryReader struct{}

func (reader QueryReader) From(values url.Values) (Query, error) {
	after, afterErr := reader.number(values.Get("after"))
	smallest, smallestErr := reader.number(values.Get("min_bytes"))
	largest, largestErr := reader.number(values.Get("max_bytes"))
	query := Query{
		Path: values.Get("path"), Text: values.Get("query"), Kind: values.Get("kind"), Extensions: values.Get("extensions"),
		After: after, Smallest: smallest, Largest: largest,
	}
	return query, reader.refusal(errors.Join(afterErr, smallestErr, largestErr))
}

func (QueryReader) number(written string) (uint64, error) {
	if written == "" {
		return 0, nil
	}
	return strconv.ParseUint(written, 10, 64)
}

func (QueryReader) refusal(err error) error {
	if err != nil {
		return problem.Messages{}.BadSearchNumber()
	}
	return nil
}
