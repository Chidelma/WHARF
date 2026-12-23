package s3

import (
	"io"
	"net/http"
)

type XMLBody struct{}

func (XMLBody) mostBytes() int64 {
	return 2 * 1024 * 1024
}

func (body XMLBody) Read(source io.Reader, headers http.Header, proof Proof) ([]byte, error) {
	details := PutDetails{Chunked: PutDetails{}.isChunked(headers)}
	text, err := io.ReadAll(io.LimitReader(BodyOpener{}.Open(source, details, proof), body.mostBytes()+1))
	if err != nil {
		return nil, err
	}
	return text, Verdict{}.Refuse(int64(len(text)) > body.mostBytes(), Faults{}.MalformedXML())
}
