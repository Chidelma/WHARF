package s3

import (
	"bufio"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"hash"
	"io"
	"strconv"
	"strings"
)

type ChunkedReader struct {
	source *bufio.Reader
	signer *ChunkSigner
	digest hash.Hash
	given  string
	left   int64
	ended  bool
}

func (ChunkedReader) mostLineBytes() int {
	return 4096
}

func NewChunkedReader(source io.Reader, signer *ChunkSigner) *ChunkedReader {
	return &ChunkedReader{source: bufio.NewReaderSize(source, ChunkedReader{}.mostLineBytes()), signer: signer, digest: sha256.New()}
}

func (reader *ChunkedReader) Read(buffer []byte) (int, error) {
	err := reader.advance(reader.betweenChunks())
	if err != nil {
		return 0, err
	}
	return reader.take(buffer)
}

func (reader *ChunkedReader) betweenChunks() bool {
	return reader.left == 0 && !reader.ended
}

func (reader *ChunkedReader) advance(between bool) error {
	if !between {
		return nil
	}
	return reader.open()
}

func (reader *ChunkedReader) open() error {
	line, err := reader.line()
	if err != nil {
		return err
	}
	size, err := reader.sizeOf(line)
	if err != nil {
		return err
	}
	_, signature, _ := strings.Cut(line, "chunk-signature=")
	reader.given, _, _ = strings.Cut(signature, ";")
	reader.left = size
	return reader.closeLast(size == 0)
}

func (reader *ChunkedReader) sizeOf(line string) (int64, error) {
	text, _, _ := strings.Cut(line, ";")
	size, err := strconv.ParseUint(strings.TrimSpace(text), 16, 63)
	return int64(size), Verdict{}.Refuse(err != nil, Faults{}.IncompleteBody())
}

func (reader *ChunkedReader) closeLast(last bool) error {
	if !last {
		return nil
	}
	return reader.finish()
}

func (reader *ChunkedReader) finish() error {
	err := reader.verify()
	if err != nil {
		return err
	}
	return reader.skipTrailer()
}

func (reader *ChunkedReader) skipTrailer() error {
	line, err := "-", error(nil)
	for err == nil && line != "" {
		line, err = reader.line()
	}
	reader.ended = err == nil
	return err
}

func (reader *ChunkedReader) take(buffer []byte) (int, error) {
	if reader.ended {
		return 0, io.EOF
	}
	count, err := reader.source.Read(buffer[:min(int64(len(buffer)), reader.left)])
	reader.digest.Write(buffer[:count])
	reader.left -= int64(count)
	return count, reader.after(err)
}

func (reader *ChunkedReader) after(err error) error {
	switch {
	case err != nil:
		return Faults{}.IncompleteBody()
	case reader.left > 0:
		return nil
	}
	return reader.close()
}

func (reader *ChunkedReader) close() error {
	line, err := reader.line()
	if err != nil {
		return err
	}
	return errors.Join(Verdict{}.Refuse(line != "", Faults{}.IncompleteBody()), reader.verify())
}

func (reader *ChunkedReader) line() (string, error) {
	text, err := reader.source.ReadSlice('\n')
	return strings.TrimRight(string(text), "\r\n"), Verdict{}.Refuse(err != nil, Faults{}.IncompleteBody())
}

func (reader *ChunkedReader) verify() error {
	digest := hex.EncodeToString(reader.digest.Sum(nil))
	reader.digest.Reset()
	return reader.signed(digest)
}

func (reader *ChunkedReader) signed(digest string) error {
	if reader.signer == nil {
		return nil
	}
	return reader.signer.Check(digest, reader.given)
}
