package changes_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/changes"
	"wharf/problem"
	"wharf/testkit"
)

func drive(t *testing.T) string {
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Docs", "Trip"), 0o755)
	os.WriteFile(filepath.Join(root, "Docs", "a.txt"), []byte("aaa"), 0o644)
	os.WriteFile(filepath.Join(root, "b.txt"), []byte("bb"), 0o644)
	return root
}

func noLeave(string) error {
	return nil
}

func TestPlainNamesAreAllowed(t *testing.T) {
	testkit.NewCheck(t).NoError(changes.ItemName{}.Check("Report 2026.pdf"))
}

func TestReservedNamesAreRefused(t *testing.T) {
	for _, name := range []string{"", ".", "..", ".wharf-trash", "a/b", "a\\b", "x.wharf-upload", strings.Repeat("a", 256)} {
		testkit.NewCheck(t).Equal("this name is not allowed", changes.ItemName{}.Check(name).Error())
	}
}

func TestWorkFilesAreKnown(t *testing.T) {
	testkit.NewCheck(t).True(changes.ItemName{}.IsWork(".abc.wharf-part"))
	testkit.NewCheck(t).True(!changes.ItemName{}.IsWork("abc.txt"))
}

func TestAFreeNameSkipsTakenNumbers(t *testing.T) {
	root := drive(t)
	os.WriteFile(filepath.Join(root, "b 2.txt"), nil, 0o644)
	testkit.NewCheck(t).Equal("b 3.txt", changes.FreeName{}.InFolder(root, "b.txt"))
	testkit.NewCheck(t).Equal(".env 2", changes.FreeName{}.Candidate(".env", 2))
	testkit.NewCheck(t).Equal("Docs 2", changes.FreeName{}.InFolder(root, "Docs"))
}

func TestADiskImageHoldsItsInside(t *testing.T) {
	root := drive(t)
	os.MkdirAll(filepath.Join(root, "Disk.SparseBundle", "bands"), 0o755)
	os.MkdirAll(filepath.Join(root, "Plain.sparsebundle"), 0o755)
	testkit.NewCheck(t).True(changes.DiskImage{}.Holds(filepath.Join(root, "Disk.SparseBundle", "bands")))
	testkit.NewCheck(t).True(!changes.DiskImage{}.Holds(filepath.Join(root, "Plain.sparsebundle")))
}

func TestAMissingDriveIsMissing(t *testing.T) {
	_, err := changes.OpenDriveRoot(filepath.Join(t.TempDir(), "gone"))
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestTheDriveRootFindsItems(t *testing.T) {
	root, _ := changes.OpenDriveRoot(drive(t))
	item, err := root.Item("Docs/a.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/a.txt", item.Relative)
	testkit.NewCheck(t).Equal(filepath.Join(root.Real(), "Docs", "a.txt"), item.Full())
	testkit.NewCheck(t).Equal("Docs/a.txt", root.RelativeOf(item.Full()))
}

func TestTheDriveRootRefusesBadItems(t *testing.T) {
	root, _ := changes.OpenDriveRoot(drive(t))
	_, bad := root.Item("a/../b")
	_, name := root.Item("")
	_, missing := root.Item("Docs/none.txt")
	_, folder := root.Item("b.txt/c")
	testkit.NewCheck(t).Equal("this path is not allowed", bad.Error())
	testkit.NewCheck(t).Equal("this path is not allowed", name.Error())
	testkit.NewCheck(t).Equal("this folder does not exist", missing.Error())
	testkit.NewCheck(t).Equal("this is not a folder", folder.Error())
}

func TestTheDriveRootRefusesFoldersOutsideAndInImages(t *testing.T) {
	path := drive(t)
	os.Symlink(t.TempDir(), filepath.Join(path, "away"))
	os.MkdirAll(filepath.Join(path, "Disk.sparsebundle", "bands"), 0o755)
	root, _ := changes.OpenDriveRoot(path)
	_, outside := root.Folder("away")
	_, image := root.Folder("Disk.sparsebundle/bands")
	_, missing := root.Folder("gone")
	testkit.NewCheck(t).Equal("this folder leads outside its drive", outside.Error())
	testkit.NewCheck(t).Equal("the files in an archive or a disk image are read-only", image.Error())
	testkit.NewCheck(t).Equal("this folder does not exist", missing.Error())
}

func TestANewFolderIsMade(t *testing.T) {
	root := drive(t)
	made, err := changes.FileChanges{}.NewFolder(root, "Docs", "New")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/New", made)
	info, _ := os.Stat(filepath.Join(root, "Docs", "New"))
	testkit.NewCheck(t).True(info.IsDir())
}

func TestANewFolderNeedsAFreeName(t *testing.T) {
	_, err := changes.FileChanges{}.NewFolder(drive(t), "", "Docs")
	var clash *problem.Conflict
	testkit.NewCheck(t).True(errors.As(err, &clash))
	testkit.NewCheck(t).Equal("Docs", strings.Join(clash.Clashes, ","))
}

func TestANewFolderNeedsAGoodPlace(t *testing.T) {
	root := drive(t)
	_, missing := changes.FileChanges{}.NewFolder(filepath.Join(root, "gone"), "", "New")
	_, name := changes.FileChanges{}.NewFolder(root, "", "..")
	testkit.NewCheck(t).Equal("this folder does not exist", missing.Error())
	testkit.NewCheck(t).Equal("this name is not allowed", name.Error())
}

func TestANewFolderInAClosedFolderCannotBeMade(t *testing.T) {
	root := drive(t)
	os.Chmod(filepath.Join(root, "Docs"), 0o500)
	defer os.Chmod(filepath.Join(root, "Docs"), 0o755)
	_, err := changes.FileChanges{}.NewFolder(root, "Docs", "New")
	testkit.NewCheck(t).True(strings.HasPrefix(err.Error(), "the folder cannot be read: Permission denied"))
}

func TestAnItemIsRenamed(t *testing.T) {
	root := drive(t)
	renamed, err := changes.FileChanges{}.Rename(root, "Docs/a.txt", "c.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/c.txt", renamed)
}

func TestARenameOnlyChangingCaseIsAllowed(t *testing.T) {
	renamed, err := changes.FileChanges{}.Rename(drive(t), "b.txt", "B.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("B.txt", renamed)
}

func TestARenameNeedsAFreeGoodName(t *testing.T) {
	root := drive(t)
	_, clash := changes.FileChanges{}.Rename(root, "b.txt", "Docs")
	_, name := changes.FileChanges{}.Rename(root, "b.txt", "a/b")
	_, missing := changes.FileChanges{}.Rename(root, "none.txt", "c.txt")
	_, drive := changes.FileChanges{}.Rename(filepath.Join(root, "gone"), "b.txt", "c.txt")
	testkit.NewCheck(t).Equal("an item with this name is already there", clash.Error())
	testkit.NewCheck(t).Equal("this name is not allowed", name.Error())
	testkit.NewCheck(t).Equal("this folder does not exist", missing.Error())
	testkit.NewCheck(t).Equal("this folder does not exist", drive.Error())
}

func TestItemsGoToTheTrashAndComeBack(t *testing.T) {
	root := drive(t)
	left := []string{}
	gone, err := changes.FileChanges{}.Trash(root, []string{"Docs/a.txt", "b.txt"}, func(path string) error {
		left = append(left, path)
		return nil
	})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/a.txt,b.txt", strings.Join(gone, ","))
	testkit.NewCheck(t).Equal(filepath.Join(root, "Docs/a.txt")+","+filepath.Join(root, "b.txt"), strings.Join(left, ","))
	records, _ := changes.FileChanges{}.TrashList(root)
	testkit.NewCheck(t).True(len(records) == 2)
	testkit.NewCheck(t).True(records[0].SizeBytes == 3)
	os.WriteFile(filepath.Join(root, "b.txt"), []byte("new"), 0o644)
	restored, err := changes.FileChanges{}.Restore(root, []string{records[1].Id})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("b 2.txt", strings.Join(restored, ","))
	left2, _ := changes.FileChanges{}.TrashList(root)
	testkit.NewCheck(t).True(len(left2) == 1)
}

func TestARestoreRemakesAMissingFolder(t *testing.T) {
	root := drive(t)
	changes.FileChanges{}.Trash(root, []string{"Docs/a.txt"}, noLeave)
	os.RemoveAll(filepath.Join(root, "Docs"))
	records, _ := changes.FileChanges{}.TrashList(root)
	restored, err := changes.FileChanges{}.Restore(root, []string{records[0].Id})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/a.txt", strings.Join(restored, ","))
}

func TestTheTrashIsEmptied(t *testing.T) {
	root := drive(t)
	changes.FileChanges{}.Trash(root, []string{"Docs"}, noLeave)
	testkit.NewCheck(t).NoError(changes.FileChanges{}.EmptyTrash(root))
	records, _ := changes.FileChanges{}.TrashList(root)
	testkit.NewCheck(t).True(len(records) == 0)
	entries, _ := os.ReadDir(filepath.Join(root, ".wharf-trash"))
	testkit.NewCheck(t).True(len(entries) == 1)
	testkit.NewCheck(t).NoError(changes.FileChanges{}.EmptyTrash(root))
}

func TestTrashStopsWhenLeavingFails(t *testing.T) {
	root := drive(t)
	_, err := changes.FileChanges{}.Trash(root, []string{"b.txt"}, func(string) error {
		return errors.New("shares cannot be saved")
	})
	testkit.NewCheck(t).Equal("shares cannot be saved", err.Error())
}

func TestTrashNeedsKnownItemsAndADrive(t *testing.T) {
	root := drive(t)
	_, missing := changes.FileChanges{}.Trash(root, []string{"none.txt"}, noLeave)
	_, drive := changes.FileChanges{}.Trash(filepath.Join(root, "gone"), []string{"b.txt"}, noLeave)
	_, list := changes.FileChanges{}.TrashList(filepath.Join(root, "gone"))
	_, restore := changes.FileChanges{}.Restore(filepath.Join(root, "gone"), nil)
	empty := changes.FileChanges{}.EmptyTrash(filepath.Join(root, "gone"))
	for _, err := range []error{missing, drive, list, restore, empty} {
		testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
	}
}

func TestOldTrashIsPurged(t *testing.T) {
	root := drive(t)
	os.MkdirAll(filepath.Join(root, ".wharf-trash", "0123456789abcdef0123456789abcdef"), 0o755)
	os.WriteFile(filepath.Join(root, ".wharf-trash", "items.jsonl"), []byte(`{"id":"0123456789abcdef0123456789abcdef","path":"old","folder":true,"size_bytes":0,"deleted_seconds":1}`+"\nnot json\n"), 0o644)
	changes.FileChanges{}.Trash(root, []string{"b.txt"}, noLeave)
	records, _ := changes.FileChanges{}.TrashList(root)
	testkit.NewCheck(t).True(len(records) == 1)
	testkit.NewCheck(t).Equal("b.txt", records[0].Path)
}

func TestABadTrashIdIsRefused(t *testing.T) {
	root := drive(t)
	os.MkdirAll(filepath.Join(root, ".wharf-trash"), 0o755)
	os.WriteFile(filepath.Join(root, ".wharf-trash", "items.jsonl"), []byte(`{"id":"../x","path":"old","folder":true,"size_bytes":0,"deleted_seconds":1}`+"\n"), 0o644)
	_, restore := changes.FileChanges{}.Restore(root, []string{"../x"})
	empty := changes.FileChanges{}.EmptyTrash(root)
	testkit.NewCheck(t).Equal("this path is not allowed", restore.Error())
	testkit.NewCheck(t).Equal("this path is not allowed", empty.Error())
}

func TestARestoreWithABadPathIsRefused(t *testing.T) {
	root := drive(t)
	os.MkdirAll(filepath.Join(root, ".wharf-trash"), 0o755)
	os.WriteFile(filepath.Join(root, ".wharf-trash", "items.jsonl"), []byte(`{"id":"0123456789abcdef0123456789abcdef","path":"../x/a","folder":true,"size_bytes":0,"deleted_seconds":1}`+"\n"+`{"id":"0123456789abcdef0123456789abcdee","path":"x/..","folder":true,"size_bytes":0,"deleted_seconds":1}`+"\n"), 0o644)
	_, path := changes.FileChanges{}.Restore(root, []string{"0123456789abcdef0123456789abcdef"})
	_, name := changes.FileChanges{}.Restore(root, []string{"0123456789abcdef0123456789abcdee"})
	testkit.NewCheck(t).Equal("this path is not allowed", path.Error())
	testkit.NewCheck(t).Equal("this name is not allowed", name.Error())
}

func TestOldUnfinishedWorkIsRemoved(t *testing.T) {
	root := drive(t)
	old := filepath.Join(root, "Docs", ".0123456789abcdef0123456789abcdef.wharf-upload")
	fresh := filepath.Join(root, ".0123456789abcdef0123456789abcdee.wharf-part")
	other := filepath.Join(root, ".short.wharf-part")
	for _, path := range []string{old, fresh, other} {
		os.WriteFile(path, []byte("x"), 0o644)
	}
	past := time.Now().Add(-48 * time.Hour)
	os.Chtimes(old, past, past)
	os.Chtimes(other, past, past)
	changes.UnfinishedWork{}.RemoveOld(root, time.Now())
	_, oldErr := os.Stat(old)
	_, freshErr := os.Stat(fresh)
	_, otherErr := os.Stat(other)
	testkit.NewCheck(t).True(oldErr != nil && freshErr == nil && otherErr == nil)
}

func TestAnAtomicTextIsWritten(t *testing.T) {
	path := filepath.Join(t.TempDir(), "list.txt")
	testkit.NewCheck(t).NoError(changes.AtomicText{}.Write(path, "one\n"))
	data, _ := os.ReadFile(path)
	testkit.NewCheck(t).Equal("one\n", string(data))
	testkit.NewCheck(t).True(changes.AtomicText{}.Write(filepath.Join(path, "x"), "") != nil)
}

func TestALockRunsItsWork(t *testing.T) {
	path := filepath.Join(t.TempDir(), ".lock")
	ran := false
	err := changes.NewFileLock(path).Hold(func() error {
		ran = true
		return nil
	})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(ran)
	testkit.NewCheck(t).True(changes.NewFileLock(filepath.Join(path, "x")).Hold(nil) != nil)
}

func TestOtherErrorsPassUnchanged(t *testing.T) {
	plain := errors.New("plain")
	testkit.NewCheck(t).True(changes.Failure{}.Of(plain) == plain)
}

func TestABadFolderPathIsRefused(t *testing.T) {
	root, _ := changes.OpenDriveRoot(drive(t))
	_, err := root.Folder("../x")
	testkit.NewCheck(t).Equal("this path is not allowed", err.Error())
}

func TestATrashThatIsAFileStopsTheTrash(t *testing.T) {
	root := drive(t)
	os.WriteFile(filepath.Join(root, ".wharf-trash"), nil, 0o644)
	_, err := changes.FileChanges{}.Trash(root, []string{"b.txt"}, noLeave)
	testkit.NewCheck(t).True(err != nil)
}

func TestAnItemInAClosedFolderCannotGoToTheTrash(t *testing.T) {
	root := drive(t)
	os.Chmod(filepath.Join(root, "Docs"), 0o500)
	defer os.Chmod(filepath.Join(root, "Docs"), 0o755)
	_, err := changes.FileChanges{}.Trash(root, []string{"Docs/a.txt"}, noLeave)
	testkit.NewCheck(t).True(strings.HasPrefix(err.Error(), "the folder cannot be read: Permission denied"))
}

func TestATrashListThatIsAFolderStopsTheTrash(t *testing.T) {
	root := drive(t)
	os.MkdirAll(filepath.Join(root, ".wharf-trash", "items.jsonl"), 0o755)
	_, err := changes.FileChanges{}.Trash(root, []string{"b.txt"}, noLeave)
	testkit.NewCheck(t).True(err != nil)
}

func TestARestoreUnderAFileFails(t *testing.T) {
	root := drive(t)
	os.MkdirAll(filepath.Join(root, ".wharf-trash", "0123456789abcdef0123456789abcdef"), 0o755)
	os.WriteFile(filepath.Join(root, ".wharf-trash", "items.jsonl"), []byte(`{"id":"0123456789abcdef0123456789abcdef","path":"b.txt/x/a","folder":true,"size_bytes":0,"deleted_seconds":1}`+"\n"), 0o644)
	_, err := changes.FileChanges{}.Restore(root, []string{"0123456789abcdef0123456789abcdef"})
	testkit.NewCheck(t).True(err != nil)
}

func TestALocalLockStaysOffTheDrive(t *testing.T) {
	ran := false
	err := changes.LocalLock{}.For("/Volumes/share/.wharf-trash").Hold(func() error {
		ran = true
		return nil
	})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(ran)
}

func TestALockUnderAFileCannotBeMade(t *testing.T) {
	path := filepath.Join(t.TempDir(), "file")
	os.WriteFile(path, nil, 0o600)
	testkit.NewCheck(t).True(changes.NewFileLock(filepath.Join(path, "inner", ".lock")).Hold(nil) != nil)
}

func TestALockThatIsAFolderCannotBeOpened(t *testing.T) {
	testkit.NewCheck(t).True(changes.NewFileLock(t.TempDir()).Hold(nil) != nil)
}

func TestPresentItemsPassAndMissingOnesStop(t *testing.T) {
	root := t.TempDir()
	os.WriteFile(filepath.Join(root, "a.txt"), []byte("a"), 0o644)
	testkit.NewCheck(t).NoError(changes.FileChanges{}.Present(root, []string{"a.txt"}))
	var missing *problem.NotFound
	testkit.NewCheck(t).True(errors.As(changes.FileChanges{}.Present(root, []string{"a.txt", "b.txt"}), &missing))
	testkit.NewCheck(t).True(changes.FileChanges{}.Present(filepath.Join(root, "gone"), []string{"a.txt"}) != nil)
}

func TestTheDriveItselfIsNotAnItem(t *testing.T) {
	var bad *problem.BadRequest
	_, err := changes.FileChanges{}.Rename(t.TempDir(), "", "x")
	testkit.NewCheck(t).True(errors.As(err, &bad))
	testkit.NewCheck(t).Equal("this path is not allowed", bad.Message)
}
