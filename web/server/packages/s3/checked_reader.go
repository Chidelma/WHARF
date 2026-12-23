package s3

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"hash"
	"io"
)

type CheckedReader struct {
	source  io.Reader
	wanted  string
	details PutDetails
	digest  hash.Hash
	count   int64
}

func NewCheckedReader(source io.Reader, wanted string, details PutDetails) *CheckedReader {
	return &CheckedReader{source: source, wanted: wanted, details: details, digest: sha256.New()}
}

func (reader *CheckedReader) Read(buffer []byte) (int, error) {
	count, err := reader.source.Read(buffer)
	reader.digest.Write(buffer[:count])
	reader.count += int64(count)
	return count, reader.ending(err, reader.details.CheckMost(reader.count))
}

func (reader *CheckedReader) ending(err error, over error) error {
	switch {
	case over != nil:
		return over
	case err != io.EOF:
		return err
	}
	return reader.verdict()
}

func (reader *CheckedReader) verdict() error {
	err := errors.Join(reader.details.CheckLength(reader.count), reader.checkHash())
	if err != nil {
		return err
	}
	return io.EOF
}

func (reader *CheckedReader) checkHash() error {
	return Verdict{}.Refuse(reader.wrongHash(), Faults{}.BodyHashMismatch())
}

func (reader *CheckedReader) wrongHash() bool {
	return reader.wanted != "" && hex.EncodeToString(reader.digest.Sum(nil)) != reader.wanted
}
