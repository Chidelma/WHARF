package browse_test

import (
	"encoding/json"
	"os"
	"path/filepath"
	"syscall"
	"testing"

	"wharf/browse"
	"wharf/testkit"
)

func driveFolder(t *testing.T) string {
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "beta", "inner"), 0o755)
	os.MkdirAll(filepath.Join(root, "Alpha"), 0o755)
	os.MkdirAll(filepath.Join(root, "Vaults", "ada"), 0o755)
	os.MkdirAll(filepath.Join(root, ".wharf-trash"), 0o755)
	os.WriteFile(filepath.Join(root, "zeta.txt"), []byte("12345"), 0o644)
	os.WriteFile(filepath.Join(root, "Bravo.ZIP"), []byte("zip"), 0o644)
	os.WriteFile(filepath.Join(root, ".hidden"), []byte(""), 0o644)
	os.WriteFile(filepath.Join(root, "movie.mp4.wharf-part"), []byte(""), 0o644)
	os.Symlink(filepath.Join(root, "nowhere"), filepath.Join(root, "broken"))
	syscall.Mkfifo(filepath.Join(root, "pipe"), 0o644)
	return root
}

func reader(root string) browse.FolderReader {
	return browse.NewFolderReader(browse.NewPrivateFolders([]string{filepath.Join(root, "Vaults")}))
}

func names(view browse.FolderView) []string {
	found := []string{}
	for _, item := range view.Items {
		found = append(found, item.Name)
	}
	return found
}

func TestAnEmptyPathIsAllowed(t *testing.T) {
	testkit.NewCheck(t).NoError(browse.RelativePath{}.Check(""))
}

func TestAnInnerPathIsAllowed(t *testing.T) {
	testkit.NewCheck(t).NoError(browse.RelativePath{}.Check("a/.b/c"))
}

func TestParentStepsAreRefused(t *testing.T) {
	testkit.NewCheck(t).Equal("this path is not allowed", browse.RelativePath{}.Check("a/../b").Error())
}

func TestALeadingSlashIsRefused(t *testing.T) {
	testkit.NewCheck(t).True(browse.RelativePath{}.Check("/a") != nil)
}

func TestABackslashIsRefused(t *testing.T) {
	testkit.NewCheck(t).True(browse.RelativePath{}.Check(`a\b`) != nil)
}

func TestFoldersComeFirstInNameOrder(t *testing.T) {
	root := driveFolder(t)
	view, err := reader(root).Read(root, "")
	testkit.NewCheck(t).NoError(err)
	found := names(view)
	testkit.NewCheck(t).True(len(found) == 5)
	testkit.NewCheck(t).Equal("Alpha", found[0])
	testkit.NewCheck(t).Equal("beta", found[1])
	testkit.NewCheck(t).Equal(".hidden", found[2])
	testkit.NewCheck(t).Equal("Bravo.ZIP", found[3])
	testkit.NewCheck(t).Equal("zeta.txt", found[4])
}

func TestItemsCarryTheirDetails(t *testing.T) {
	root := driveFolder(t)
	view, _ := reader(root).Read(root, "")
	testkit.NewCheck(t).True(view.Items[2].Hidden)
	testkit.NewCheck(t).True(view.Items[3].Opens)
	testkit.NewCheck(t).True(view.Items[4].SizeBytes == 5)
	testkit.NewCheck(t).Equal("file", view.Items[4].Kind)
	testkit.NewCheck(t).True(*view.Items[4].ModifiedSeconds > 0)
	testkit.NewCheck(t).Equal("folder", view.Items[0].Kind)
	testkit.NewCheck(t).True(!view.Items[0].Opens)
}

func TestAnInnerFolderIsListed(t *testing.T) {
	root := driveFolder(t)
	view, _ := reader(root).Read(root, "beta")
	testkit.NewCheck(t).Equal("inner", names(view)[0])
	testkit.NewCheck(t).Equal("beta", view.Path)
}

func TestAMissingFolderIsNotFound(t *testing.T) {
	root := driveFolder(t)
	_, err := reader(root).Read(root, "nothing")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAMissingRootIsNotFound(t *testing.T) {
	_, err := reader("/no/such").Read("/no/such/root", "")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAFileCannotBeListed(t *testing.T) {
	root := driveFolder(t)
	_, err := reader(root).Read(root, "zeta.txt")
	testkit.NewCheck(t).Equal("this is not a folder", err.Error())
}

func TestAPathThroughAFileCannotBeRead(t *testing.T) {
	root := driveFolder(t)
	_, err := reader(root).Read(root, "zeta.txt/inner")
	testkit.NewCheck(t).Equal("the folder cannot be read: other error", err.Error())
}

func TestALinkOutOfTheDriveIsRefused(t *testing.T) {
	root := driveFolder(t)
	os.Symlink(t.TempDir(), filepath.Join(root, "away"))
	_, err := reader(root).Read(root, "away")
	testkit.NewCheck(t).Equal("this folder leads outside its drive", err.Error())
}

func TestAClosedFolderCannotBeRead(t *testing.T) {
	root := driveFolder(t)
	closed := filepath.Join(root, "Alpha")
	os.Chmod(closed, 0o000)
	defer os.Chmod(closed, 0o755)
	_, err := reader(root).Read(root, "Alpha")
	testkit.NewCheck(t).Equal("the folder cannot be read: permission denied", err.Error())
}

func TestTheVaultsFolderIsCoveredWithoutCase(t *testing.T) {
	root := driveFolder(t)
	private := browse.NewPrivateFolders([]string{filepath.Join(root, "Vaults")})
	testkit.NewCheck(t).True(private.Covers(root, "vaults/ada"))
	testkit.NewCheck(t).True(!private.Covers(root, "beta"))
}

func TestALinkToTheVaultsFolderIsCovered(t *testing.T) {
	root := driveFolder(t)
	os.Symlink(filepath.Join(root, "Vaults"), filepath.Join(root, "door"))
	private := browse.NewPrivateFolders([]string{filepath.Join(root, "Vaults")})
	testkit.NewCheck(t).True(private.Covers(root, "door"))
}

func TestAMissingPrivateFolderStillHides(t *testing.T) {
	private := browse.NewPrivateFolders([]string{"/no/such/Vaults"})
	testkit.NewCheck(t).True(private.Hides("/no/such/vaults"))
}

func TestWharfNamesAreKnown(t *testing.T) {
	testkit.NewCheck(t).True(browse.ItemNames{}.IsWharfs(".wharf"))
	testkit.NewCheck(t).True(browse.ItemNames{}.IsWharfs("a.wharf-upload"))
	testkit.NewCheck(t).True(!browse.ItemNames{}.IsWharfs("wharf"))
}

func TestOnlyArchivesThatGoReadsOpen(t *testing.T) {
	testkit.NewCheck(t).True(browse.ItemNames{}.Opens("Photos.TGZ"))
	testkit.NewCheck(t).True(!browse.ItemNames{}.Opens("Disk.Qcow2"))
	testkit.NewCheck(t).True(!browse.ItemNames{}.Opens("Old.7z"))
	testkit.NewCheck(t).True(!browse.ItemNames{}.Opens("notes.txt"))
}

func TestAViewIsSortedAndLimited(t *testing.T) {
	view := browse.NewFolderReader(browse.NewPrivateFolders(nil)).View("in", []browse.ItemView{{Name: "b", Kind: "file"}, {Name: "a", Kind: "folder"}})
	testkit.NewCheck(t).Equal("a", view.Items[0].Name)
	testkit.NewCheck(t).Equal("in", view.Path)
}

func TestAFolderAnswerHasTheFieldsOfTheRustServer(t *testing.T) {
	root := driveFolder(t)
	view, _ := reader(root).Read(root, "beta")
	text, _ := json.Marshal(view)
	testkit.NewCheck(t).Equal(`{"path":"beta","items":[{"name":"inner","kind":"folder","size_bytes":`, string(text)[:69])
	testkit.NewCheck(t).True(json.Valid(text))
	testkit.NewCheck(t).Equal(`"truncated":false,"read_only":false,"archive":false}`, string(text)[len(text)-52:])
}

func TestOneItemIsReadUnderAnotherName(t *testing.T) {
	root := driveFolder(t)
	found := browse.FolderReader{}.Item("Label", filepath.Join(root, "zeta.txt"))
	testkit.NewCheck(t).Equal("Label", found[0].Name)
	testkit.NewCheck(t).True(len(browse.FolderReader{}.Item("x", filepath.Join(root, "broken"))) == 0)
}

func TestItemsAreSortedFoldersFirst(t *testing.T) {
	sorted := browse.FolderReader{}.Sorted([]browse.ItemView{{Name: "b", Kind: "file"}, {Name: "A", Kind: "folder"}})
	testkit.NewCheck(t).Equal("A", sorted[0].Name)
}

func TestAnEntryIsViewedByItsDetails(t *testing.T) {
	info, err := os.Stat(driveFolder(t))
	testkit.NewCheck(t).NoError(err)
	items := browse.FolderReader{}.ViewOfEntry("here", info)
	testkit.NewCheck(t).True(len(items) == 1 && items[0].Kind == "folder")
}

func TestSystemAndWharfNamesAreHiddenFromApps(t *testing.T) {
	names := browse.ItemNames{}
	for _, name := range []string{".DS_Store", "$RECYCLE.BIN", ".wharf", "a.wharf-part"} {
		testkit.NewCheck(t).True(names.HiddenFromApps(name))
	}
	testkit.NewCheck(t).True(!names.HiddenFromApps(".env"))
}
