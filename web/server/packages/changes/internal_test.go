package changes

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"syscall"
	"testing"
	"time"

	"wharf/testkit"
)

type brokenEntry struct {
	fs.DirEntry
}

func (brokenEntry) Info() (fs.FileInfo, error) {
	return nil, errors.New("gone")
}

func crossing() error {
	return &os.LinkError{Op: "rename", Err: syscall.EXDEV}
}

func TestAFileIsCopiedAcrossDrives(t *testing.T) {
	folder := t.TempDir()
	from, to := filepath.Join(folder, "a.txt"), filepath.Join(folder, "b.txt")
	os.WriteFile(from, []byte("abc"), 0o640)
	testkit.NewCheck(t).NoError(Relocation{}.after(crossing(), from, to))
	data, _ := os.ReadFile(to)
	_, err := os.Stat(from)
	testkit.NewCheck(t).Equal("abc", string(data))
	testkit.NewCheck(t).True(errors.Is(err, fs.ErrNotExist))
}

func TestAFolderIsCopiedAcrossDrives(t *testing.T) {
	folder := t.TempDir()
	from, to := filepath.Join(folder, "a"), filepath.Join(folder, "b")
	os.MkdirAll(filepath.Join(from, "inner"), 0o755)
	os.WriteFile(filepath.Join(from, "inner", "c.txt"), []byte("c"), 0o644)
	testkit.NewCheck(t).NoError(Relocation{}.after(crossing(), from, to))
	data, _ := os.ReadFile(filepath.Join(to, "inner", "c.txt"))
	testkit.NewCheck(t).Equal("c", string(data))
}

func TestALinkIsNotCopiedAcrossDrives(t *testing.T) {
	folder := t.TempDir()
	from := filepath.Join(folder, "link")
	os.Symlink(folder, from)
	err := Relocation{}.after(crossing(), from, filepath.Join(folder, "b"))
	testkit.NewCheck(t).True(errors.Is(err, os.ErrInvalid))
	_, err = os.Lstat(from)
	testkit.NewCheck(t).NoError(err)
}

func TestAMissingItemIsNotCopied(t *testing.T) {
	folder := t.TempDir()
	err := Relocation{}.after(crossing(), filepath.Join(folder, "none"), filepath.Join(folder, "b"))
	testkit.NewCheck(t).True(errors.Is(err, fs.ErrNotExist))
}

func TestACopyThatCannotBeReadOrWrittenFails(t *testing.T) {
	folder := t.TempDir()
	from := filepath.Join(folder, "a.txt")
	os.WriteFile(from, []byte("abc"), 0o000)
	testkit.NewCheck(t).True(Relocation{}.copyFile(from, filepath.Join(folder, "b.txt"), 0o644) != nil)
	os.Chmod(from, 0o644)
	testkit.NewCheck(t).True(Relocation{}.copyFile(from, from, 0o644) != nil)
}

func TestALockOnAClosedFileFails(t *testing.T) {
	file, _ := os.Create(filepath.Join(t.TempDir(), ".lock"))
	file.Close()
	testkit.NewCheck(t).True(FileLock{}.whileLocked(file, 0, nil) != nil)
}

func TestABusyLockIsSkipped(t *testing.T) {
	lock := NewFileLock(filepath.Join(t.TempDir(), "a.lock"))
	runs := 0
	count := func() error { runs++; return nil }
	testkit.NewCheck(t).NoError(lock.HoldIfFree(count))
	testkit.NewCheck(t).NoError(lock.Hold(func() error { return lock.HoldIfFree(count) }))
	testkit.NewCheck(t).True(runs == 1)
}

func TestAWriteErrorClosesTheFile(t *testing.T) {
	file, _ := os.Create(filepath.Join(t.TempDir(), "a"))
	err := TrashBin{}.closed(file, errors.New("full"))
	testkit.NewCheck(t).Equal("full", err.Error())
	testkit.NewCheck(t).True(file.Close() != nil)
}

func TestAMissingItemCannotGoToTheTrash(t *testing.T) {
	root, _ := OpenDriveRoot(t.TempDir())
	_, err := OpenTrashBin(root).put(ItemPath{Parent: root.Real(), Name: "none"}, 1)
	testkit.NewCheck(t).True(errors.Is(err, fs.ErrNotExist))
}

func TestAVanishedWorkFileHasNoChangeTime(t *testing.T) {
	now := time.Now()
	testkit.NewCheck(t).True(UnfinishedWork{}.lastChange(filepath.Join(t.TempDir(), "none"), now).Equal(now))
	testkit.NewCheck(t).True(UnfinishedWork{}.later(now, brokenEntry{}, nil).Equal(now))
}
