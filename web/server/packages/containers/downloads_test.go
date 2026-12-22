package containers_test

import (
	"archive/zip"
	"bytes"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"testing"

	"wharf/browse"
	"wharf/containers"
	"wharf/preview"
	"wharf/testkit"
)

func zipNames(t *testing.T, answer *http.Response) string {
	data, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).NoError(err)
	reader, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	testkit.NewCheck(t).NoError(err)
	text := ""
	for _, file := range reader.File {
		text += file.Name + ","
	}
	return text
}

func textDrive(t *testing.T) string {
	root := fileDrive(t)
	file, _ := os.Create(filepath.Join(root, "Docs", "text.zip"))
	writer := zip.NewWriter(file)
	part, _ := writer.Create("hello.txt")
	part.Write([]byte("hello world"))
	writer.Close()
	file.Close()
	return root
}

func nothingPrivate() browse.PrivateFolders {
	return browse.NewPrivateFolders(nil)
}

func zipOf(t *testing.T, root string, rest string) (*http.Response, error) {
	return containers.Downloads{}.Zip(spot(root, "", rest), nothingPrivate(), rest)
}

func refusedZip(t *testing.T, root string, rest string) string {
	_, err := zipOf(t, root, rest)
	return err.Error()
}

func refusedItem(root string, base string, rest string) string {
	_, err := containers.Downloads{}.Item(spot(root, base, rest), "name", nothingPrivate())
	return err.Error()
}

func sent(t *testing.T, root string, path string, ranged string) (*http.Response, string) {
	answer, err := containers.Files{}.Answer(spot(root, "", path), preview.WantedFile{Range: ranged})
	testkit.NewCheck(t).NoError(err)
	data, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).NoError(err)
	return answer, string(data)
}

func TestAFolderDownloadsAsAZip(t *testing.T) {
	answer, err := zipOf(t, fileDrive(t), "Docs")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("note.txt,", zipNames(t, answer))
}

func TestAnArchiveDownloadsAsAZipOfItsItems(t *testing.T) {
	answer, err := zipOf(t, fileDrive(t), "Photos/trip.zip/day1")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("a.jpg,.b.jpg,", zipNames(t, answer))
}

func TestZipDownloadsAreRefusedWhereTheyMayNotGo(t *testing.T) {
	root := fileDrive(t)
	check := testkit.NewCheck(t)
	check.Equal("this folder does not exist", refusedZip(t, root, ".wharf-trash"))
	check.Equal("this folder does not exist", refusedZip(t, root, "Nothing"))
	check.Equal("this is not a folder", refusedZip(t, root, "Docs/note.txt"))
	check.Equal("this is not a folder", refusedZip(t, root, "Photos/trip.zip/notes.txt"))
	check.Equal(outsideText(), refusedZip(t, root, "out.zip"))
}

func TestAShareCannotZipWhatALinkPointsToOutsideIt(t *testing.T) {
	root := fileDrive(t)
	os.Symlink(filepath.Join(root, "Photos"), filepath.Join(root, "Docs", "away"))
	_, folder := containers.Downloads{}.Zip(spot(root, "Docs", "away"), nothingPrivate(), "away")
	_, archive := containers.Downloads{}.Zip(spot(root, "Docs", "away/trip.zip"), nothingPrivate(), "trip.zip")
	testkit.NewCheck(t).Equal(outsideText(), folder.Error())
	testkit.NewCheck(t).Equal(outsideText(), archive.Error())
	testkit.NewCheck(t).Equal(outsideText(), refusedItem(root, "Docs", "away"))
}

func TestAChosenItemIsItsRealPath(t *testing.T) {
	root := fileDrive(t)
	item, err := containers.Downloads{}.Item(spot(root, "", "Docs/link.txt"), "link.txt", nothingPrivate())
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(filepath.Base(item.Path) == "far.txt")
	testkit.NewCheck(t).Equal("link.txt", item.Name)
}

func TestItemsInsideAnArchiveComeOneAtATime(t *testing.T) {
	root := fileDrive(t)
	check := testkit.NewCheck(t)
	check.Equal("Download the items of an archive one at a time", refusedItem(root, "", "Photos/trip.zip/notes.txt"))
	check.Equal("this folder does not exist", refusedItem(root, "", "Docs/none.txt"))
	check.Equal(outsideText(), refusedItem(root, "", "out.zip"))
}

func TestAWholeArchiveCanBeAChosenItem(t *testing.T) {
	item, err := containers.Downloads{}.Item(spot(fileDrive(t), "", "Photos/trip.zip"), "trip.zip", nothingPrivate())
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(filepath.Base(item.Path) == "trip.zip")
}

func TestAFileInsideAZipIsSentWhole(t *testing.T) {
	answer, body := sent(t, textDrive(t), "Docs/text.zip/hello.txt", "")
	check := testkit.NewCheck(t)
	check.Equal("hello world", body)
	check.Equal("11", answer.Header.Get("Content-Length"))
	check.Equal("text/plain", answer.Header.Get("Content-Type"))
	check.Equal("", answer.Header.Get("Content-Range"))
	check.True(answer.StatusCode == 200 && answer.ContentLength == 11)
}

func TestAPartOfAFileInsideAZipIsSent(t *testing.T) {
	answer, body := sent(t, textDrive(t), "Docs/text.zip/hello.txt", "bytes=6-8")
	check := testkit.NewCheck(t)
	check.Equal("wor", body)
	check.Equal("bytes 6-8/11", answer.Header.Get("Content-Range"))
	check.True(answer.StatusCode == 206 && answer.ContentLength == 3)
}

func shortZip(t *testing.T) string {
	root := fileDrive(t)
	file, _ := os.Create(filepath.Join(root, "Docs", "short.zip"))
	writer := zip.NewWriter(file)
	part, _ := writer.CreateRaw(&zip.FileHeader{Name: "cut.txt", CompressedSize64: 3, UncompressedSize64: 100})
	part.Write([]byte("abc"))
	writer.Close()
	file.Close()
	return root
}

func failureOfPart(t *testing.T, ranged string) error {
	answer, err := containers.Files{}.Answer(spot(shortZip(t), "", "Docs/short.zip/cut.txt"), preview.WantedFile{Range: ranged})
	testkit.NewCheck(t).NoError(err)
	_, err = io.ReadAll(answer.Body)
	return err
}

func TestAFileInsideAZipThatEndsEarlyBreaksTheDownload(t *testing.T) {
	testkit.NewCheck(t).True(failureOfPart(t, "") != nil)
	testkit.NewCheck(t).True(failureOfPart(t, "bytes=50-") != nil)
}

func TestAMissingFileInsideAZipIsNotSent(t *testing.T) {
	_, err := containers.Files{}.Answer(spot(textDrive(t), "", "Docs/text.zip/none.txt"), preview.WantedFile{})
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}
