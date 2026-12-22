package archives_test

import (
	"archive/zip"
	"errors"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"testing/iotest"

	"wharf/archives"
	"wharf/problem"
	"wharf/testkit"
)

func contentZip(t *testing.T, header *zip.FileHeader) string {
	path := filepath.Join(t.TempDir(), "read.zip")
	file, _ := os.Create(path)
	writer := zip.NewWriter(file)
	writer.RegisterCompressor(99, func(out io.Writer) (io.WriteCloser, error) { return nopCloser{out}, nil })
	writer.Create("folder/")
	part, _ := writer.Create("folder/hello.txt")
	part.Write([]byte("hello world"))
	extra, _ := writer.CreateHeader(header)
	extra.Write([]byte("secret"))
	writer.Close()
	file.Close()
	return path
}

type nopCloser struct {
	io.Writer
}

func (nopCloser) Close() error {
	return nil
}

func lockedZip(t *testing.T) string {
	return contentZip(t, &zip.FileHeader{Name: "locked.txt", Flags: 1})
}

func TestTheLibraryReadsAFileInsideAZip(t *testing.T) {
	data, size, err := archives.ArchiveLibrary{}.Read(lockedZip(t), "folder/hello.txt", 100)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("hello world", string(data))
	testkit.NewCheck(t).True(size == 11)
}

func TestTheLibraryReadsOnlyTheLimit(t *testing.T) {
	data, size, _ := archives.ArchiveLibrary{}.Read(lockedZip(t), "folder/hello.txt", 5)
	testkit.NewCheck(t).Equal("hello", string(data))
	testkit.NewCheck(t).True(size == 11)
}

func TestAFolderInsideAZipIsNotAFile(t *testing.T) {
	_, _, err := archives.ArchiveLibrary{}.Read(lockedZip(t), "folder", 5)
	testkit.NewCheck(t).Equal("this is not a file", err.Error())
}

func TestAMissingFileInsideAZipDoesNotExist(t *testing.T) {
	_, _, err := archives.ArchiveLibrary{}.Read(lockedZip(t), "folder/nothing.txt", 5)
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestABrokenZipIsNotRead(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.zip")
	os.WriteFile(path, []byte("nope"), 0o644)
	_, _, err := archives.ArchiveLibrary{}.Read(path, "a.txt", 5)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestALockedFileInsideAZipIsRefused(t *testing.T) {
	_, _, err := archives.ArchiveLibrary{}.Read(lockedZip(t), "locked.txt", 5)
	testkit.NewCheck(t).Equal("this file is locked with a password", err.Error())
}

func TestAnUnknownZipMethodCannotBeOpened(t *testing.T) {
	path := contentZip(t, &zip.FileHeader{Name: "odd.txt", Method: 99})
	_, _, err := archives.ArchiveLibrary{}.Read(path, "odd.txt", 5)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestAMissingZipCannotBeRead(t *testing.T) {
	_, err := archives.NewZipTree(10).Read(filepath.Join(t.TempDir(), "none.zip"), 0, 5)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestTheLibraryReadsAFileInsideATar(t *testing.T) {
	data, size, err := archives.ArchiveLibrary{}.Read(writeTar(t, "a.tgz", true), "dir/x.txt", 100)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("hi", string(data))
	testkit.NewCheck(t).True(size == 2)
}

func TestTheLibraryReadsAPlainTar(t *testing.T) {
	data, _, err := archives.ArchiveLibrary{}.Read(writeTar(t, "a.tar", false), "dir/x.txt", 1)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("h", string(data))
}

func TestAPositionPastTheTarEndIsUnreadable(t *testing.T) {
	_, err := archives.NewTarTree(10).Read(writeTar(t, "a.tar", false), archives.ArchiveKind{}.Tar(), 40, 1)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestAMissingTarCannotBeRead(t *testing.T) {
	_, err := archives.NewTarTree(10).Read(filepath.Join(t.TempDir(), "none.tar"), archives.ArchiveKind{}.Tar(), 0, 1)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestABrokenGzipTarCannotBeRead(t *testing.T) {
	_, err := archives.NewTarTree(10).Read(writeTar(t, "a.tgz", false), archives.ArchiveKind{}.Gzip(), 0, 1)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestAPartThatEndsEarlyIsRefused(t *testing.T) {
	_, err := archives.PartRead{}.Of(strings.NewReader("ab"), 5)
	testkit.NewCheck(t).Equal("this file cannot be opened: the file inside ends too early", err.Error())
}

func TestAPartThatFailsIsUnreadable(t *testing.T) {
	_, err := archives.PartRead{}.Of(iotest.ErrReader(errors.New("pulled out")), 5)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}
