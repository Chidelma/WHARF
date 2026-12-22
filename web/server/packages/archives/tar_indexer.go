package archives

import (
	"archive/tar"
	"bufio"
	"compress/bzip2"
	"compress/gzip"
	"errors"
	"io"
	"os"
	"strings"
)

type TarIndexer struct {
	most int
}

func NewTarIndexer(most int) TarIndexer {
	return TarIndexer{most: most}
}

func (indexer TarIndexer) Index(path string, kind string) (*ArchiveIndex, error) {
	file, err := os.Open(path)
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	defer file.Close()
	source, err := indexer.source(bufio.NewReader(file), kind)
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	return indexer.fill(NewArchiveIndex(indexer.most), tar.NewReader(source))
}

func (TarIndexer) source(file io.Reader, kind string) (io.Reader, error) {
	switch kind {
	case ArchiveKind{}.Gzip():
		return gzip.NewReader(file)
	case ArchiveKind{}.Bzip2():
		return bzip2.NewReader(file), nil
	}
	return file, nil
}

func (indexer TarIndexer) fill(index *ArchiveIndex, reader *tar.Reader) (*ArchiveIndex, error) {
	header, err := reader.Next()
	for ; err == nil; header, err = reader.Next() {
		failure := indexer.add(index, header)
		if failure != nil {
			return nil, failure
		}
	}
	return indexer.finished(index, err)
}

func (TarIndexer) finished(index *ArchiveIndex, err error) (*ArchiveIndex, error) {
	if !errors.Is(err, io.EOF) {
		return nil, ArchiveFailure{}.Of(err)
	}
	return index, nil
}

func (indexer TarIndexer) add(index *ArchiveIndex, header *tar.Header) error {
	if header.Typeflag != tar.TypeDir && header.Typeflag != tar.TypeReg {
		return nil
	}
	return index.Add(strings.ToValidUTF8(header.Name, "\uFFFD"), indexer.entryOf(header))
}

func (indexer TarIndexer) entryOf(header *tar.Header) TreeEntry {
	return TreeEntry{
		Folder:          header.Typeflag == tar.TypeDir,
		SizeBytes:       uint64(max(header.Size, 0)),
		ModifiedSeconds: indexer.seconds(header.ModTime.Unix()),
	}
}

func (TarIndexer) seconds(seconds int64) *int64 {
	if seconds < 0 {
		return nil
	}
	return &seconds
}
