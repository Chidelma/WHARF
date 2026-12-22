package zips_test

import (
	"archive/zip"
	"bytes"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
	"time"

	"wharf/archives"
	"wharf/browse"
	"wharf/testkit"
	"wharf/zips"
)

func parsed(t *testing.T, text string) string {
	names, err := zips.ChosenNames{}.Parse(text)
	testkit.NewCheck(t).NoError(err)
	return strings.Join(names, ",")
}

func refusal(text string) string {
	_, err := zips.ChosenNames{}.Parse(text)
	return err.Error()
}

func unzipped(t *testing.T, answer *http.Response) string {
	data, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).NoError(err)
	reader, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	testkit.NewCheck(t).NoError(err)
	text := ""
	for _, file := range reader.File {
		text += file.Name + "=" + contentOf(t, file) + ";"
	}
	return text
}

func contentOf(t *testing.T, file *zip.File) string {
	opened, err := file.Open()
	testkit.NewCheck(t).NoError(err)
	data, err := io.ReadAll(opened)
	testkit.NewCheck(t).NoError(err)
	return string(data)
}

func drive(t *testing.T) string {
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Photos", "2024"), 0o755)
	os.MkdirAll(filepath.Join(root, "Vaults", "ada"), 0o755)
	os.MkdirAll(filepath.Join(root, ".wharf-trash"), 0o755)
	os.WriteFile(filepath.Join(root, "Photos", "2024", "trip.jpg"), []byte("trip"), 0o644)
	os.WriteFile(filepath.Join(root, "notes.txt"), []byte("notes"), 0o644)
	os.WriteFile(filepath.Join(root, "Vaults", "ada", "secret.txt"), []byte("secret"), 0o644)
	os.WriteFile(filepath.Join(root, ".wharf-drive"), []byte("id"), 0o644)
	os.Symlink(filepath.Join(root, "notes.txt"), filepath.Join(root, "Photos", "link.txt"))
	return root
}

func folderZip(root string, private browse.PrivateFolders) *http.Response {
	return zips.ZipAnswer{}.Of("", func(entries zips.ZipEntry) error {
		return zips.NewDriveZip(entries).Folder(root, private)
	})
}

func itemsZip(items []zips.ZipItem) *http.Response {
	return zips.ZipAnswer{}.Of("Docs/Old/", func(entries zips.ZipEntry) error {
		return zips.NewDriveZip(entries).Items(items)
	})
}

func failureOf(answer *http.Response) error {
	_, err := io.ReadAll(answer.Body)
	return err
}

func TestChosenNamesComeOnceAndInOrder(t *testing.T) {
	testkit.NewCheck(t).Equal("a,b", parsed(t, "b/a//b/"))
}

func TestNoNamesAreRefused(t *testing.T) {
	testkit.NewCheck(t).Equal("this name is not allowed", refusal("//"))
}

func TestTooManyNamesAreRefused(t *testing.T) {
	text := strings.Builder{}
	for number := range 10_001 {
		text.WriteString(strconv.Itoa(number) + "/")
	}
	testkit.NewCheck(t).Equal("Choose at most 10000 items for one zip", refusal(text.String()))
}

func TestADriveZipLeavesOutWharfsFilesPrivateFoldersAndLinks(t *testing.T) {
	root := drive(t)
	answer := folderZip(root, browse.NewPrivateFolders([]string{filepath.Join(root, "Vaults")}))
	testkit.NewCheck(t).Equal("Photos/=;Photos/2024/=;Photos/2024/trip.jpg=trip;notes.txt=notes;", unzipped(t, answer))
}

func TestChosenItemsKeepTheirOwnNames(t *testing.T) {
	root := drive(t)
	answer := itemsZip([]zips.ZipItem{
		{Path: filepath.Join(root, "Photos", "2024"), Name: "2024"},
		{Path: filepath.Join(root, "notes.txt"), Name: "notes.txt"},
		{Path: filepath.Join(root, ".wharf-drive"), Name: ".wharf-drive"},
	})
	testkit.NewCheck(t).Equal("attachment; filename*=UTF-8''Old.zip", answer.Header.Get("Content-Disposition"))
	testkit.NewCheck(t).Equal("2024/=;2024/trip.jpg=trip;notes.txt=notes;", unzipped(t, answer))
}

func TestTheTopOfADriveIsCalledDrive(t *testing.T) {
	answer := folderZip(t.TempDir(), browse.NewPrivateFolders(nil))
	testkit.NewCheck(t).Equal("attachment; filename*=UTF-8''drive.zip", answer.Header.Get("Content-Disposition"))
	testkit.NewCheck(t).Equal("", unzipped(t, answer))
}

func TestAFolderThatCannotBeReadBreaksTheDownload(t *testing.T) {
	answer := folderZip(filepath.Join(t.TempDir(), "gone"), browse.NewPrivateFolders(nil))
	testkit.NewCheck(t).True(failureOf(answer) != nil)
}

func TestAMissingItemBreaksTheDownload(t *testing.T) {
	answer := itemsZip([]zips.ZipItem{{Path: filepath.Join(t.TempDir(), "gone"), Name: "gone"}})
	testkit.NewCheck(t).True(failureOf(answer) != nil)
}

func TestAFileThatCannotBeReadBreaksTheDownload(t *testing.T) {
	root := t.TempDir()
	os.WriteFile(filepath.Join(root, "closed.txt"), []byte("closed"), 0o000)
	testkit.NewCheck(t).True(failureOf(folderZip(root, browse.NewPrivateFolders(nil))) != nil)
}

func TestAStoppedDownloadStopsTheZip(t *testing.T) {
	root := drive(t)
	answer := folderZip(root, browse.NewPrivateFolders(nil))
	answer.Body.Close()
	testkit.NewCheck(t).True(failureOf(answer) != nil)
}

func written(t *testing.T, write func(zips.ZipEntry) error) *zip.Reader {
	var out bytes.Buffer
	writer := zip.NewWriter(&out)
	testkit.NewCheck(t).NoError(write(zips.NewZipEntry(writer)))
	writer.Close()
	reader, err := zip.NewReader(bytes.NewReader(out.Bytes()), int64(out.Len()))
	testkit.NewCheck(t).NoError(err)
	return reader
}

func TestTimesOutsideAZipsRangeBecome1980(t *testing.T) {
	reader := written(t, func(entries zips.ZipEntry) error {
		entries.Folder("early", time.Unix(0, 0))
		entries.Folder("late", time.Date(2200, 1, 1, 0, 0, 0, 0, time.UTC))
		return entries.Folder("good", time.Date(2024, 5, 6, 7, 8, 10, 0, time.UTC))
	})
	check := testkit.NewCheck(t)
	check.Equal("1980-01-01T00:00:00Z", reader.File[0].Modified.UTC().Format(time.RFC3339))
	check.Equal("1980-01-01T00:00:00Z", reader.File[1].Modified.UTC().Format(time.RFC3339))
	check.Equal("2024-05-06T07:08:10Z", reader.File[2].Modified.UTC().Format(time.RFC3339))
}

func tarFile(t *testing.T) (string, []archives.ArchiveMember) {
	file := filepath.Join(t.TempDir(), "a.zip")
	out, _ := os.Create(file)
	writer := zip.NewWriter(out)
	writer.Create("day1/")
	part, _ := writer.Create("day1/a.txt")
	part.Write([]byte("abc"))
	writer.Close()
	out.Close()
	members, err := archives.ArchiveLibrary{}.Members(file, "")
	testkit.NewCheck(t).NoError(err)
	return file, members
}

func archiveZip(file string, members []archives.ArchiveMember) *http.Response {
	return zips.ZipAnswer{}.Of("a.zip", func(entries zips.ZipEntry) error {
		return zips.NewArchiveZip(entries).Write(file, members)
	})
}

func TestAFolderInsideAnArchiveBecomesAZip(t *testing.T) {
	file, members := tarFile(t)
	testkit.NewCheck(t).Equal("day1/=;day1/a.txt=abc;", unzipped(t, archiveZip(file, members)))
}

func longName() string {
	return strings.Repeat("a", 70_000)
}

func TestAnArchiveItemWithoutATimeGets1980(t *testing.T) {
	file, members := tarFile(t)
	members[1].Entry.ModifiedSeconds = nil
	testkit.NewCheck(t).Equal("day1/=;day1/a.txt=abc;", unzipped(t, archiveZip(file, members)))
}

func TestAnArchiveItemKeepsItsTime(t *testing.T) {
	file, members := tarFile(t)
	when := int64(1_700_000_000)
	members[1].Entry.ModifiedSeconds = &when
	reader := written(t, func(entries zips.ZipEntry) error {
		return zips.NewArchiveZip(entries).Write(file, members)
	})
	testkit.NewCheck(t).Equal("2023-11-14T22:13:20Z", reader.File[1].Modified.UTC().Format(time.RFC3339))
}

func TestANameThatDoesNotFitInAZipBreaksTheDownload(t *testing.T) {
	root := drive(t)
	check := testkit.NewCheck(t)
	check.True(failureOf(itemsZip([]zips.ZipItem{{Path: root, Name: longName()}})) != nil)
	check.True(failureOf(itemsZip([]zips.ZipItem{{Path: filepath.Join(root, "notes.txt"), Name: longName()}})) != nil)
	file, members := tarFile(t)
	members[1].Path = longName()
	check.True(failureOf(archiveZip(file, members)) != nil)
}

func TestAShorterFileInAnArchiveBreaksTheDownload(t *testing.T) {
	file, members := tarFile(t)
	members[1].Entry.SizeBytes = 9
	testkit.NewCheck(t).True(failureOf(archiveZip(file, members)) != nil)
}
