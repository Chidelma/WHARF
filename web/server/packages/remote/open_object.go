package remote

import "io"

type OpenObject struct {
	Length int64
	Range  string
	Body   io.ReadCloser
}
