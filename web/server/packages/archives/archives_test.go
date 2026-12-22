package archives_test

import (
	"archive/tar"
	"archive/zip"
	"bytes"
	"compress/gzip"
	"encoding/base64"
	"encoding/binary"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"testing"
	"time"

	"wharf/archives"
	"wharf/problem"
	"wharf/testkit"
)

func names(entries []archives.TreeEntry) string {
	text := ""
	for _, entry := range entries {
		text += entry.Name + ","
	}
	return text
}

func windowsField(seconds int64) []byte {
	field := make([]byte, 36)
	binary.LittleEndian.PutUint16(field, 0x000a)
	binary.LittleEndian.PutUint16(field[2:], 32)
	binary.LittleEndian.PutUint16(field[8:], 1)
	binary.LittleEndian.PutUint16(field[10:], 24)
	binary.LittleEndian.PutUint64(field[12:], uint64(seconds+11_644_473_600)*10_000_000)
	return field
}

func unixField(flags byte, seconds uint32) []byte {
	field := []byte{0x55, 0x54, 5, 0, flags, 0, 0, 0, 0}
	binary.LittleEndian.PutUint32(field[5:], seconds)
	return field
}

func dosTime(header *zip.FileHeader, moment time.Time) {
	header.ModifiedDate = uint16((moment.Year()-1980)<<9 | int(moment.Month())<<5 | moment.Day())
	header.ModifiedTime = uint16(moment.Hour()<<11 | moment.Minute()<<5 | moment.Second()/2)
}

func writeZip(t *testing.T, headers []*zip.FileHeader) string {
	path := filepath.Join(t.TempDir(), "test.zip")
	file, _ := os.Create(path)
	writer := zip.NewWriter(file)
	for _, header := range headers {
		part, _ := writer.CreateHeader(header)
		part.Write([]byte("abc"))
	}
	writer.Close()
	file.Close()
	return path
}

func sampleZip(t *testing.T) string {
	local := time.Date(2024, 5, 6, 7, 8, 10, 0, time.Local)
	dos := &zip.FileHeader{Name: "dos.txt"}
	dosTime(dos, local)
	link := &zip.FileHeader{Name: "link"}
	link.SetMode(fs.ModeSymlink | 0o777)
	broken := &zip.FileHeader{Name: "broken.txt"}
	broken.ModifiedDate = 1 << 5
	early := &zip.FileHeader{Name: "early.txt", Extra: append(windowsField(-5), unixField(0, 0)...)}
	dosTime(early, local)
	return writeZip(t, []*zip.FileHeader{
		{Name: "Docs/"},
		{Name: "Docs/a.txt", Extra: unixField(1, 1_700_000_000)},
		{Name: "top.txt", Extra: windowsField(1_600_000_000)},
		{Name: "../evil.txt"},
		{Name: "b\\c.txt"},
		{Name: "caf\x82.txt"},
		{Name: "Docs/a.txt/"},
		dos, link, broken, early,
	})
}

func zipIndex(t *testing.T) *archives.ArchiveIndex {
	index, err := archives.NewZipIndexer(100).Index(sampleZip(t))
	testkit.NewCheck(t).NoError(err)
	return index
}

func TestTheZipRootIsListed(t *testing.T) {
	root, _ := zipIndex(t).List("")
	testkit.NewCheck(t).Equal("Docs,top.txt,b,café.txt,dos.txt,broken.txt,early.txt,", names(root))
}

func TestAFolderEntryReplacesAFile(t *testing.T) {
	inner, _ := zipIndex(t).List("Docs")
	testkit.NewCheck(t).Equal("a.txt,", names(inner))
	testkit.NewCheck(t).True(inner[0].Folder)
}

func TestBackslashesMakeFolders(t *testing.T) {
	inner, _ := zipIndex(t).List("b")
	testkit.NewCheck(t).Equal("c.txt,", names(inner))
	testkit.NewCheck(t).True(inner[0].SizeBytes == 3)
}

func seconds(t *testing.T, index *archives.ArchiveIndex, path string) string {
	entry, _ := index.Find(path)
	if entry.ModifiedSeconds == nil {
		return "none"
	}
	return strconv.FormatInt(*entry.ModifiedSeconds, 10)
}

func TestZipTimesComeFromTheFields(t *testing.T) {
	index := zipIndex(t)
	testkit.NewCheck(t).Equal("1600000000", seconds(t, index, "top.txt"))
	testkit.NewCheck(t).Equal(strconv.FormatInt(time.Date(2024, 5, 6, 7, 8, 10, 0, time.Local).Unix(), 10), seconds(t, index, "dos.txt"))
	testkit.NewCheck(t).Equal(seconds(t, index, "dos.txt"), seconds(t, index, "early.txt"))
	testkit.NewCheck(t).Equal("none", seconds(t, index, "broken.txt"))
}

func TestAnUnknownZipItemIsMissing(t *testing.T) {
	_, err := zipIndex(t).List("nothing")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAFileIsNotAFolder(t *testing.T) {
	_, err := zipIndex(t).List("top.txt")
	testkit.NewCheck(t).Equal("this is not a folder", err.Error())
}

func TestABrokenZipCannotBeOpened(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.zip")
	os.WriteFile(path, []byte("nope"), 0o644)
	_, err := archives.NewZipIndexer(10).Index(path)
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestTooManyZipItemsAreRefused(t *testing.T) {
	_, err := archives.NewZipIndexer(2).Index(sampleZip(t))
	testkit.NewCheck(t).Equal("there are too many items to show", err.Error())
}

func writeTar(t *testing.T, name string, gzipped bool) string {
	var raw bytes.Buffer
	writer := tar.NewWriter(&raw)
	when := time.Unix(1_700_000_000, 0)
	writer.WriteHeader(&tar.Header{Name: "dir/", Typeflag: tar.TypeDir, ModTime: when})
	writer.WriteHeader(&tar.Header{Name: "dir/x.txt", Typeflag: tar.TypeReg, Size: 2, ModTime: when})
	writer.Write([]byte("hi"))
	writer.WriteHeader(&tar.Header{Name: "old.txt", Typeflag: tar.TypeReg, ModTime: time.Unix(-10, 0), Format: tar.FormatGNU})
	writer.WriteHeader(&tar.Header{Name: "link", Typeflag: tar.TypeSymlink, Linkname: "dir"})
	writer.WriteHeader(&tar.Header{Name: "x/../y", Typeflag: tar.TypeReg})
	writer.Close()
	data := raw.Bytes()
	if gzipped {
		var packed bytes.Buffer
		zipper := gzip.NewWriter(&packed)
		zipper.Write(data)
		zipper.Close()
		data = packed.Bytes()
	}
	path := filepath.Join(t.TempDir(), name)
	os.WriteFile(path, data, 0o644)
	return path
}

func TestATarIsListed(t *testing.T) {
	index, err := archives.NewTarIndexer(10).Index(writeTar(t, "a.tar", false), archives.ArchiveKind{}.Tar())
	testkit.NewCheck(t).NoError(err)
	root, _ := index.List("")
	testkit.NewCheck(t).Equal("dir,old.txt,", names(root))
	testkit.NewCheck(t).Equal("1700000000", seconds(t, index, "dir/x.txt"))
	testkit.NewCheck(t).Equal("none", seconds(t, index, "old.txt"))
}

func TestAGzipTarIsListed(t *testing.T) {
	index, err := archives.NewTarIndexer(10).Index(writeTar(t, "a.tgz", true), archives.ArchiveKind{}.Gzip())
	testkit.NewCheck(t).NoError(err)
	inner, _ := index.List("dir")
	testkit.NewCheck(t).Equal("x.txt,", names(inner))
}

func TestABzip2TarIsListed(t *testing.T) {
	data, _ := base64.StdEncoding.DecodeString("QlpoOTFBWSZTWXDlXzUAAI77gMmAAAFAAfeAAIRkYB5ACAggAHQKqI9KPSGgNqD1PQRUjRoAAAPu68LWKgc0qiRw6MiwKi6iYkIkBg+yMYJQqyDa0CyGS3nqqohZq550T046J1zTog9NsL3Xe2FsP+GOmqUjcXckU4UJBw5V81A=")
	path := filepath.Join(t.TempDir(), "a.tar.bz2")
	os.WriteFile(path, data, 0o644)
	index, err := archives.NewTarIndexer(10).Index(path, archives.ArchiveKind{}.Bzip2())
	testkit.NewCheck(t).NoError(err)
	inner, _ := index.List("dir")
	testkit.NewCheck(t).Equal("x.txt,", names(inner))
}

func TestABrokenGzipCannotBeOpened(t *testing.T) {
	_, err := archives.NewTarIndexer(10).Index(writeTar(t, "a.tgz", false), archives.ArchiveKind{}.Gzip())
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestABrokenTarCannotBeOpened(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.tar")
	os.WriteFile(path, bytes.Repeat([]byte("x"), 700), 0o644)
	_, err := archives.NewTarIndexer(10).Index(path, archives.ArchiveKind{}.Tar())
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestAMissingTarCannotBeOpened(t *testing.T) {
	_, err := archives.NewTarIndexer(10).Index(filepath.Join(t.TempDir(), "none.tar"), archives.ArchiveKind{}.Tar())
	testkit.NewCheck(t).Equal("this file cannot be opened: No such file or directory (os error 2)", err.Error())
}

func TestTooManyTarItemsAreRefused(t *testing.T) {
	_, err := archives.NewTarIndexer(1).Index(writeTar(t, "a.tar", false), archives.ArchiveKind{}.Tar())
	testkit.NewCheck(t).Equal("there are too many items to show", err.Error())
}

func TestTheKindComesFromTheEnding(t *testing.T) {
	kinds := archives.ArchiveKind{}
	testkit.NewCheck(t).Equal("zip", kinds.Of("A.ZIP"))
	testkit.NewCheck(t).Equal("gzip", kinds.Of("a.tar.gz"))
	testkit.NewCheck(t).Equal("bzip2", kinds.Of("a.tbz2"))
	testkit.NewCheck(t).Equal("tar", kinds.Of("a.tar"))
	testkit.NewCheck(t).True(!kinds.Opens("a.7z") && !kinds.Opens("a.iso") && !kinds.Opens("a.tar.xz"))
}

func TestTheLibraryListsBothKinds(t *testing.T) {
	library := archives.ArchiveLibrary{}
	inner, err := library.List(sampleZip(t), "Docs")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("a.txt,", names(inner))
	inner, _ = library.List(writeTar(t, "a.tar", false), "dir")
	testkit.NewCheck(t).Equal("x.txt,", names(inner))
	testkit.NewCheck(t).True(library.Opens("b.tgz"))
}

func TestTheLibraryReportsABrokenFile(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.zip")
	os.WriteFile(path, []byte("nope"), 0o644)
	_, err := archives.ArchiveLibrary{}.List(path, "")
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(err, &unopened))
}

func TestInnerPathsAreCleaned(t *testing.T) {
	clean, safe := archives.InnerPath{}.Clean("./a//b\\c")
	testkit.NewCheck(t).Equal("a/b/c", clean)
	testkit.NewCheck(t).True(safe)
	_, safe = archives.InnerPath{}.Clean("a/\x00")
	testkit.NewCheck(t).True(!safe)
	_, safe = archives.InnerPath{}.Clean("./")
	testkit.NewCheck(t).True(!safe)
}
