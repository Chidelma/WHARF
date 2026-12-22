package remote

import "encoding/xml"

type fileAnswer struct {
	answer
	tag    string
	length int64
}

func (reply fileAnswer) hiddenError() bool {
	found := serviceError{}
	return xml.Unmarshal(reply.body, &found) == nil && found.Code != ""
}
