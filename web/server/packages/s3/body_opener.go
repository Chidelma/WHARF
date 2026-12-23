package s3

import "io"

type BodyOpener struct{}

func (opener BodyOpener) Open(file io.Reader, details PutDetails, proof Proof) io.Reader {
	return NewCheckedReader(opener.plain(file, details, proof), proof.BodyHash, details)
}

func (BodyOpener) plain(file io.Reader, details PutDetails, proof Proof) io.Reader {
	if details.Chunked {
		return NewChunkedReader(file, proof.Chunks)
	}
	return file
}
