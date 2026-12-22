package remote

import "encoding/xml"

type finishedParts struct {
	XMLName xml.Name       `xml:"CompleteMultipartUpload"`
	Parts   []finishedPart `xml:"Part"`
}
