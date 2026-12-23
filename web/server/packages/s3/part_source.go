package s3

import "io"

type PartSource struct {
	Number  int
	Source  io.Reader
	Bytes   int64
	Details PutDetails
}
