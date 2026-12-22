package s3

import "strings"

type Target struct {
	Bucket string
	Key    string
}

func NewTarget(path string) Target {
	bucket, key, _ := strings.Cut(strings.TrimPrefix(path, "/"), "/")
	return Target{Bucket: bucket, Key: key}
}
