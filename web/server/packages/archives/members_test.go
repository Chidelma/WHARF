package archives_test

import (
	"archive/zip"
	"errors"
	"io"
	"os"
	"path/filepath"
	"testing"

	"wharf/archives"
	"wharf/testkit"
)

func memberPaths(members []archives.ArchiveMember) string {
	text := ""
	for _, member := range members {
		text += member.Path + ","
	}
	return text
}

func collected(t *testing.T, file string, folder string) (string, error) {
	members, err := archives.ArchiveLibrary{}.Members(file, folder)
	testkit.NewCheck(t).NoError(err)
	text := ""
	err = archives.ArchiveLibrary{}.Each(file, members, func(member archives.ArchiveMember, content io.Reader) error {
		text += member.Path + "=" + read(member, content) + ";"
		return nil
	})
	return text, err
}

func read(member archives.ArchiveMember, content io.Reader) string {
	if member.Entry.Folder {
		return "/"
	}
	data, _ := io.ReadAll(io.LimitReader(content, int64(member.Entry.SizeBytes)))
	return string(data)
}

func refused() error {
	return errors.New("stop")
}

func refuseFiles(member archives.ArchiveMember, _ io.Reader) error {
	if member.Entry.Folder {
		return nil
	}
	return refused()
}

func refuseAll(archives.ArchiveMember, io.Reader) error {
	return refused()
}

func visit(t *testing.T, file string, folder string, visitor func(archives.ArchiveMember, io.Reader) error) error {
	members, err := archives.ArchiveLibrary{}.Members(file, folder)
	testkit.NewCheck(t).NoError(err)
	return archives.ArchiveLibrary{}.Each(file, members, visitor)
}

func TestTheMembersOfAZipFolderAreNamedFromThatFolder(t *testing.T) {
	members, err := archives.ArchiveLibrary{}.Members(lockedZip(t), "folder")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("hello.txt,", memberPaths(members))
}

func TestEveryMemberOfATarIsVisitedWithItsContent(t *testing.T) {
	text, err := collected(t, writeTar(t, "a.tar", false), "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("dir=/;dir/x.txt=hi;old.txt=;", text)
}

func TestAFolderOfAGzipTarIsVisited(t *testing.T) {
	text, err := collected(t, writeTar(t, "a.tgz", true), "dir")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("x.txt=hi;", text)
}

func TestFoldersAndFilesOfAZipAreVisited(t *testing.T) {
	text, err := collected(t, sampleZip(t), "b")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("c.txt=abc;", text)
}

func TestAVisitorStopsAZip(t *testing.T) {
	testkit.NewCheck(t).Equal("stop", visit(t, sampleZip(t), "", refuseFiles).Error())
}

func TestAVisitorStopsATarAtAFolder(t *testing.T) {
	testkit.NewCheck(t).Equal("stop", visit(t, writeTar(t, "a.tar", false), "", refuseAll).Error())
}

func TestAVisitorStopsATarAtAFile(t *testing.T) {
	testkit.NewCheck(t).Equal("stop", visit(t, writeTar(t, "a.tar", false), "", refuseFiles).Error())
}

func TestALockedFileStopsTheMembersOfItsFolder(t *testing.T) {
	_, err := archives.ArchiveLibrary{}.Members(lockedZip(t), "")
	testkit.NewCheck(t).Equal("this file is locked with a password", err.Error())
}

func TestALockedFileIsNotOpened(t *testing.T) {
	_, err := archives.ArchiveLibrary{}.File(lockedZip(t), "locked.txt")
	testkit.NewCheck(t).Equal("this file is locked with a password", err.Error())
}

func TestAFileInATarIsFound(t *testing.T) {
	member, err := archives.ArchiveLibrary{}.File(writeTar(t, "a.tar", false), "dir/x.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("x.txt", member.Path)
	testkit.NewCheck(t).True(member.Entry.SizeBytes == 2)
}

func TestAFolderIsNotAFileInAnArchive(t *testing.T) {
	_, err := archives.ArchiveLibrary{}.File(sampleZip(t), "Docs")
	testkit.NewCheck(t).Equal("this is not a file", err.Error())
}

func TestTheMembersOfAFileAreRefused(t *testing.T) {
	_, err := archives.ArchiveLibrary{}.Members(sampleZip(t), "top.txt")
	testkit.NewCheck(t).Equal("this is not a folder", err.Error())
}

func TestABrokenArchiveHasNoMembersOrFiles(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.zip")
	os.WriteFile(path, []byte("nope"), 0o644)
	_, noMembers := archives.ArchiveLibrary{}.Members(path, "")
	_, noFile := archives.ArchiveLibrary{}.File(path, "a")
	testkit.NewCheck(t).True(noMembers != nil && noFile != nil)
}

func TestAnArchiveThatIsGoneCannotBeVisited(t *testing.T) {
	gone := filepath.Join(t.TempDir(), "gone")
	testkit.NewCheck(t).True(archives.ArchiveLibrary{}.Each(gone+".zip", nil, refuseAll) != nil)
	testkit.NewCheck(t).True(archives.ArchiveLibrary{}.Each(gone+".tar", nil, refuseAll) != nil)
	testkit.NewCheck(t).True(archives.NewZipTree(10).CheckOpen(gone+".zip", nil) != nil)
}

func TestABrokenGzipCannotBeVisited(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.tgz")
	os.WriteFile(path, []byte("nope"), 0o644)
	testkit.NewCheck(t).True(archives.ArchiveLibrary{}.Each(path, nil, refuseAll) != nil)
}

func TestATarThatEndsBeforeAWantedFileIsAFailure(t *testing.T) {
	later := []archives.ArchiveMember{{Position: 99}}
	testkit.NewCheck(t).True(archives.ArchiveLibrary{}.Each(writeTar(t, "a.tar", false), later, refuseAll) != nil)
}

func TestAZipFileWithAnUnknownMethodIsAFailure(t *testing.T) {
	file := contentZip(t, &zip.FileHeader{Name: "odd.txt", Method: 99})
	testkit.NewCheck(t).True(visit(t, file, "", func(archives.ArchiveMember, io.Reader) error { return nil }) != nil)
}
