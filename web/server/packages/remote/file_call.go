package remote

import "net/url"

type fileCall struct {
	method string
	key    string
	query  url.Values
	source string
	part   filePart
	action string
}
