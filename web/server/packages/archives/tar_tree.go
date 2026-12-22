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

type TarTree struct {
	most int
}

func NewTarTree(most int) TarTree {
	return TarTree{most: most}
}

func (tree TarTree) Index(path string, kind string) (*ArchiveIndex, error) {
	file, err := os.Open(path)
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	defer file.Close()
	source, err := tree.source(bufio.NewReader(file), kind)
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	return tree.fill(NewArchiveIndex(tree.most), tar.NewReader(source))
}

func (tree TarTree) Read(path string, kind string, position int, wanted uint64) ([]byte, error) {
	file, err := os.Open(path)
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	defer file.Close()
	source, err := tree.source(bufio.NewReader(file), kind)
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	return tree.readAt(tar.NewReader(source), position, wanted)
}

func (TarTree) readAt(reader *tar.Reader, position int, wanted uint64) ([]byte, error) {
	for range position + 1 {
		_, err := reader.Next()
		if err != nil {
			return nil, ArchiveFailure{}.Of(err)
		}
	}
	return PartRead{}.Of(reader, wanted)
}

func (TarTree) source(file io.Reader, kind string) (io.Reader, error) {
	switch kind {
	case ArchiveKind{}.Gzip():
		return gzip.NewReader(file)
	case ArchiveKind{}.Bzip2():
		return bzip2.NewReader(file), nil
	}
	return file, nil
}

func (tree TarTree) fill(index *ArchiveIndex, reader *tar.Reader) (*ArchiveIndex, error) {
	position := 0
	header, err := reader.Next()
	for ; err == nil; header, err = reader.Next() {
		failure := tree.add(index, header, position)
		position++
		if failure != nil {
			return nil, failure
		}
	}
	return tree.finished(index, err)
}

func (TarTree) finished(index *ArchiveIndex, err error) (*ArchiveIndex, error) {
	if !errors.Is(err, io.EOF) {
		return nil, ArchiveFailure{}.Of(err)
	}
	return index, nil
}

func (tree TarTree) add(index *ArchiveIndex, header *tar.Header, position int) error {
	if header.Typeflag != tar.TypeDir && header.Typeflag != tar.TypeReg {
		return nil
	}
	return index.Add(strings.ToValidUTF8(header.Name, "\uFFFD"), tree.entryOf(header), position)
}

func (tree TarTree) entryOf(header *tar.Header) TreeEntry {
	return TreeEntry{
		Folder:          header.Typeflag == tar.TypeDir,
		SizeBytes:       uint64(max(header.Size, 0)),
		ModifiedSeconds: tree.seconds(header.ModTime.Unix()),
	}
}

func (TarTree) seconds(seconds int64) *int64 {
	if seconds < 0 {
		return nil
	}
	return &seconds
}
