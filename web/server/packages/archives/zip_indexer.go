package archives

import (
	"archive/zip"
	"errors"
	"io/fs"
	"strings"
)

type ZipIndexer struct {
	most int
}

func NewZipIndexer(most int) ZipIndexer {
	return ZipIndexer{most: most}
}

func (ZipIndexer) folderEndings() string {
	return "/\\"
}

func (indexer ZipIndexer) Index(path string) (*ArchiveIndex, error) {
	reader, err := indexer.open(path)
	if err != nil {
		return nil, err
	}
	defer reader.Close()
	return indexer.fill(NewArchiveIndex(indexer.most), reader.File)
}

func (ZipIndexer) open(path string) (*zip.ReadCloser, error) {
	reader, err := zip.OpenReader(path)
	if err != nil && !errors.Is(err, zip.ErrInsecurePath) {
		return nil, ArchiveFailure{}.Of(err)
	}
	return reader, nil
}

func (indexer ZipIndexer) fill(index *ArchiveIndex, files []*zip.File) (*ArchiveIndex, error) {
	for _, file := range files {
		err := indexer.add(index, file)
		if err != nil {
			return nil, err
		}
	}
	return index, nil
}

func (indexer ZipIndexer) add(index *ArchiveIndex, file *zip.File) error {
	if file.Mode()&fs.ModeSymlink != 0 {
		return nil
	}
	name := ZipName{}.Of(file)
	return index.Add(name, indexer.entryOf(name, file))
}

func (indexer ZipIndexer) entryOf(name string, file *zip.File) TreeEntry {
	return TreeEntry{
		Folder:          name != "" && strings.ContainsRune(indexer.folderEndings(), rune(name[len(name)-1])),
		SizeBytes:       file.UncompressedSize64,
		ModifiedSeconds: ZipStamp{}.Seconds(file),
	}
}
