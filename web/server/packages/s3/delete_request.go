package s3

import (
	"encoding/xml"
	"slices"
)

type DeleteRequest struct {
	Objects []DeleteTarget `xml:"Object"`
	Quiet   bool           `xml:"Quiet"`
}

func (DeleteRequest) mostKeys() int {
	return 1000
}

func (request DeleteRequest) Parse(text []byte) (DeleteRequest, error) {
	parsed := DeleteRequest{}
	err := xml.Unmarshal(text, &parsed)
	broken := []bool{err != nil, len(parsed.Objects) > request.mostKeys()}
	return parsed, Verdict{}.Refuse(slices.Contains(broken, true), Faults{}.MalformedXML())
}
