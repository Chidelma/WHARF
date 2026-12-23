package s3

import (
	"bytes"
	"encoding/base64"
	"net/http"
	"slices"
	"strconv"
	"strings"
)

type PutDetails struct {
	Meta    map[string]string
	MD5     []byte
	Length  int64
	Known   bool
	Chunked bool
}

func (PutDetails) notReady() []string {
	return []string{"If-Match", "If-None-Match", "X-Amz-Server-Side-Encryption-Customer-Algorithm"}
}

func (PutDetails) streaming() string {
	return "STREAMING-"
}

func (PutDetails) awsChunked() string {
	return "aws-chunked"
}

func ReadPutDetails(headers http.Header) (PutDetails, error) {
	details := PutDetails{Chunked: PutDetails{}.isChunked(headers)}
	err := details.checkReady(headers)
	if err != nil {
		return PutDetails{}, err
	}
	details.Length, details.Known = details.lengthOf(headers)
	details.Meta, err = Meta{}.From(headers)
	if err != nil {
		return PutDetails{}, err
	}
	details.MD5, err = details.md5Of(headers.Get("Content-MD5"))
	return details, err
}

func (details PutDetails) CheckDigest(digest []byte) error {
	return Verdict{}.Refuse(details.wrongDigest(digest), Faults{}.BadDigest())
}

func (details PutDetails) CheckLength(received int64) error {
	return Verdict{}.Refuse(details.wrongLength(received), Faults{}.IncompleteBody())
}

func (details PutDetails) CheckMost(received int64) error {
	return Verdict{}.Refuse(details.tooLong(received), Faults{}.IncompleteBody())
}

func (details PutDetails) wrongDigest(digest []byte) bool {
	return details.MD5 != nil && !bytes.Equal(details.MD5, digest)
}

func (details PutDetails) wrongLength(received int64) bool {
	return details.Known && details.Length != received
}

func (details PutDetails) tooLong(received int64) bool {
	return details.Known && received > details.Length
}

func (details PutDetails) isChunked(headers http.Header) bool {
	streamed := strings.HasPrefix(headers.Get(ClaimReader{}.payloadHeader()), details.streaming())
	return streamed || strings.Contains(headers.Get("Content-Encoding"), details.awsChunked())
}

func (details PutDetails) checkReady(headers http.Header) error {
	asked := slices.ContainsFunc(details.notReady(), func(name string) bool {
		return len(headers.Values(name)) > 0
	})
	return Verdict{}.Refuse(asked, Faults{}.NotImplemented())
}

func (details PutDetails) lengthOf(headers http.Header) (int64, bool) {
	length, err := strconv.ParseUint(headers.Get(details.lengthHeader()), 10, 63)
	return int64(length), err == nil
}

func (details PutDetails) lengthHeader() string {
	if details.Chunked {
		return "X-Amz-Decoded-Content-Length"
	}
	return "Content-Length"
}

func (details PutDetails) md5Of(text string) ([]byte, error) {
	if text == "" {
		return nil, nil
	}
	digest, err := base64.StdEncoding.DecodeString(text)
	return digest, Verdict{}.Refuse(err != nil, Faults{}.BadContentMD5())
}
