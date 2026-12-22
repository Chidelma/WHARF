package drives

import "strings"

type MirrorPair struct {
	Drive    string `json:"drive"`
	Endpoint string `json:"endpoint"`
	Bucket   string `json:"bucket"`
}

func (pair MirrorPair) SameBucket(endpoint string, bucket string) bool {
	return pair.plain(pair.Endpoint) == pair.plain(endpoint) && strings.TrimSpace(pair.Bucket) == strings.TrimSpace(bucket)
}

func (MirrorPair) plain(endpoint string) string {
	return strings.ToLower(strings.TrimRight(strings.TrimSpace(endpoint), "/"))
}
