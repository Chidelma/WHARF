package s3

import (
	"errors"
	"os"
	"path/filepath"
	"syscall"
	"testing"

	"wharf/testkit"
)

func TestADetailThatCannotGoOnTheFileGoesOnTheShelf(t *testing.T) {
	check := testkit.NewCheck(t)
	root := t.TempDir()
	target := filepath.Join(root, "a.txt")
	check.NoError(os.WriteFile(target, []byte("a"), 0o600))
	info, err := os.Stat(target)
	check.NoError(err)
	record := NoteRecord{Size: info.Size(), Modified: uint64(info.ModTime().UnixNano()), ETag: `"shelf"`}
	check.NoError(NewNoteWriter(root).Ahead(filepath.Join(root, "no-part"), target, record))
	found, fits := NewNotes(root).Read(target)
	check.True(fits)
	check.Equal(`"shelf"`, found.ETag)
}

func TestAttributesCannotBeWrittenEverywhere(t *testing.T) {
	check := testkit.NewCheck(t)
	check.True(errors.Is(AttributeWriter{}.Write("/dev/null", []byte("x")), errors.ErrUnsupported))
	locked := filepath.Join(t.TempDir(), "locked")
	check.NoError(os.WriteFile(locked, nil, 0o400))
	check.True(AttributeWriter{}.Write(locked, []byte("x")) != nil)
	check.True(AttributeWriter{}.set("a\x00b", []byte("x")) != nil)
}

func TestAFolderThatAppearsWhileItIsMadeIsFine(t *testing.T) {
	testkit.NewCheck(t).NoError(KeyFolders{}.create(t.TempDir()))
}

func TestAWorkFileThatIsGoneCannotBePlaced(t *testing.T) {
	root := t.TempDir()
	writer := ObjectWriter{root: root, target: filepath.Join(root, "a"), work: filepath.Join(root, "gone")}
	_, err := writer.place(`"x"`, nil)
	testkit.NewCheck(t).True(errors.Is(err, os.ErrNotExist))
}

func TestAFullDriveIsNamed(t *testing.T) {
	testkit.NewCheck(t).Equal("XWharfDriveFull", Faults{}.Of(syscall.ENOSPC).Code)
}
