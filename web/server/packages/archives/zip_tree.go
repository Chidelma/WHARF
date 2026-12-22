package archives

import (
	"archive/zip"
	"errors"
	"io/fs"
	"strings"

	"wharf/problem"
)

type ZipTree struct {
	most int
}

func NewZipTree(most int) ZipTree {
	return ZipTree{most: most}
}

func (ZipTree) folderEndings() string {
	return "/\\"
}

func (tree ZipTree) Index(path string) (*ArchiveIndex, error) {
	reader, err := tree.open(path)
	if err != nil {
		return nil, err
	}
	defer reader.Close()
	return tree.fill(NewArchiveIndex(tree.most), reader.File)
}

func (tree ZipTree) Read(path string, position int, wanted uint64) ([]byte, error) {
	reader, err := tree.open(path)
	if err != nil {
		return nil, err
	}
	defer reader.Close()
	return tree.readFile(reader.File[position], wanted)
}

func (ZipTree) encryptedFlag() uint16 {
	return 1
}

func (tree ZipTree) readFile(file *zip.File, wanted uint64) ([]byte, error) {
	if file.Flags&tree.encryptedFlag() != 0 {
		return nil, problem.Messages{}.Locked()
	}
	opened, err := file.Open()
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	defer opened.Close()
	return PartRead{}.Of(opened, wanted)
}

func (ZipTree) open(path string) (*zip.ReadCloser, error) {
	reader, err := zip.OpenReader(path)
	if err != nil && !errors.Is(err, zip.ErrInsecurePath) {
		return nil, ArchiveFailure{}.Of(err)
	}
	return reader, nil
}

func (tree ZipTree) fill(index *ArchiveIndex, files []*zip.File) (*ArchiveIndex, error) {
	for position, file := range files {
		err := tree.add(index, file, position)
		if err != nil {
			return nil, err
		}
	}
	return index, nil
}

func (tree ZipTree) add(index *ArchiveIndex, file *zip.File, position int) error {
	if file.Mode()&fs.ModeSymlink != 0 {
		return nil
	}
	name := ZipName{}.Of(file)
	return index.Add(name, tree.entryOf(name, file), position)
}

func (tree ZipTree) entryOf(name string, file *zip.File) TreeEntry {
	return TreeEntry{
		Folder:          name != "" && strings.ContainsRune(tree.folderEndings(), rune(name[len(name)-1])),
		SizeBytes:       file.UncompressedSize64,
		ModifiedSeconds: ZipStamp{}.Seconds(file),
	}
}
