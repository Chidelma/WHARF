package s3

import "encoding/xml"

type CompleteRequest struct {
	Parts []CompletePart `xml:"Part"`
}

func (request CompleteRequest) Parse(text []byte) (CompleteRequest, error) {
	parsed := CompleteRequest{}
	err := xml.Unmarshal(text, &parsed)
	return parsed, Verdict{}.Refuse(err != nil, Faults{}.MalformedXML())
}
