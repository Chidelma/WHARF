package places_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/drives"
	"wharf/places"
	"wharf/problem"
	"wharf/settings"
	"wharf/sharing"
	"wharf/testkit"
	"wharf/volumes"
)

func editShares(key string) string {
	return `{"shares":[` +
		`{"id":"1","label":"Docs","place":{"owner":"ada","drive":"` + key + `","path":"Docs"},"people":{"bea":"edit"}},` +
		`{"id":"2","label":"Note","place":{"owner":"ada","drive":"` + key + `","path":"note.txt"},"people":{"bea":"view"}}]}`
}

func editSetUpWith(t *testing.T, access string, shares func(string) string) (places.Places, string, string, string) {
	root := t.TempDir()
	folder := t.TempDir()
	key := drives.DriveKey{}.Of(root)
	os.MkdirAll(filepath.Join(root, "Vaults", "ada", "Docs", "Trip"), 0o755)
	os.WriteFile(filepath.Join(folder, "accounts.json"), []byte(`{"accounts":[{"name":"ada"},{"name":"Bea"},{"name":"cy"}]}`), 0o600)
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte(shares(key)), 0o600)
	os.WriteFile(filepath.Join(root, "Vaults", "ada", "note.txt"), []byte("ada note"), 0o644)
	os.WriteFile(filepath.Join(root, "Vaults", "ada", "Docs", "a.txt"), []byte("a"), 0o644)
	os.WriteFile(filepath.Join(root, "top.txt"), []byte("t"), 0o644)
	found := settings.ServerSettings{
		SharedDrives: []settings.SharedDrive{{Path: root, Access: access}},
		People:       settings.PeopleSetup{Drives: []string{root}},
		Folder:       folder,
	}
	list := volumes.NewVolumeList(fixedMounts{paths: []string{root}}, noSpace{}, time.Second)
	return places.New(found, list), key, root, folder
}

func editSetUp(t *testing.T, access string) (places.Places, string, string, string) {
	return editSetUpWith(t, access, editShares)
}

func twoVaultShares(key string) string {
	return `{"shares":[` +
		`{"id":"1","label":"Docs","place":{"owner":"ada","drive":"` + key + `","path":"Docs"},"people":{"bea":"edit"}},` +
		`{"id":"2","label":"Cy","place":{"owner":"cy","drive":"` + key + `","path":"Stuff"},"people":{"bea":"edit"}}]}`
}

func sharesIn(t *testing.T, folder string) string {
	book, _ := sharing.ShareBook{}.Load(folder)
	parts := []string{}
	for _, share := range book.Shares {
		parts = append(parts, share.Label+"@"+share.Place.Path)
	}
	return strings.Join(parts, " ")
}

func TestAPersonMakesAFolderInTheirFiles(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	paths, err := found.Edits().NewFolder(person("ada"), "mine-"+key, "Docs", "New")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/New", strings.Join(paths, ","))
	_, err = os.Stat(filepath.Join(root, "Vaults", "ada", "Docs", "New"))
	testkit.NewCheck(t).NoError(err)
}

func TestAnEditorMakesAFolderInAShare(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	paths, err := found.Edits().NewFolder(person("Bea"), "shared-"+key, "Docs/Trip", "Day 2")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/Trip/Day 2", strings.Join(paths, ","))
	_, err = os.Stat(filepath.Join(root, "Vaults", "ada", "Docs", "Trip", "Day 2"))
	testkit.NewCheck(t).NoError(err)
}

func TestTheAdminMakesAFolderOnADrive(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	paths, err := found.Edits().NewFolder(admin(), key, "", "Shared")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Shared", strings.Join(paths, ","))
}

func TestWritesAreRefusedWhereTheyMayNotGo(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	cases := map[string]error{}
	_, cases["view"] = found.Edits().NewFolder(person("Bea"), "shared-"+key, "Note", "x")
	_, cases["list"] = found.Edits().NewFolder(person("Bea"), "shared-"+key, "", "x")
	_, cases["admin"] = found.Edits().NewFolder(person("Bea"), key, "", "x")
	_, cases["vaults"] = found.Edits().NewFolder(admin(), key, "Vaults", "x")
	_, cases["path"] = found.Edits().NewFolder(admin(), key, "a/../b", "x")
	_, cases["name"] = found.Edits().NewFolder(admin(), key, "", "..")
	_, cases["drive"] = found.Edits().NewFolder(admin(), "0000000000000000", "", "x")
	_, cases["nobody"] = found.Edits().NewFolder(places.Visitor{}, "mine-"+key, "", "x")
	_, cases["stranger"] = found.Edits().NewFolder(person("Bea"), "shared-"+key, "Nope", "x")
	want := map[string]string{
		"view":     "you can only view this. Ask the person who shared it for the right to edit",
		"list":     "Open one of the shared folders first. Nothing can be added next to them",
		"admin":    "only an admin can do this",
		"vaults":   "this folder does not exist",
		"path":     "this path is not allowed",
		"name":     "this name is not allowed",
		"drive":    "this drive is not shared",
		"nobody":   "sign in first",
		"stranger": "this folder does not exist",
	}
	for name, err := range cases {
		testkit.NewCheck(t).Equal(want[name], err.Error())
	}
}

func TestAReadOnlyDriveRefusesWrites(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-only")
	_, mine := found.Edits().NewFolder(person("ada"), "mine-"+key, "", "x")
	_, admin := found.Edits().NewFolder(admin(), key, "", "x")
	_, shared := found.Edits().NewFolder(person("Bea"), "shared-"+key, "Docs", "x")
	for _, err := range []error{mine, admin, shared} {
		testkit.NewCheck(t).Equal("this drive is shared for reading only", err.Error())
	}
}

func TestALinkOutOfAShareRefusesWrites(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	os.Symlink(filepath.Join(root, "Vaults", "ada"), filepath.Join(root, "Vaults", "ada", "Docs", "back"))
	_, err := found.Edits().NewFolder(person("Bea"), "shared-"+key, "Docs/back", "x")
	testkit.NewCheck(t).Equal("this folder leads outside its drive", err.Error())
}

func TestBrokenSharesStopSharedWrites(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte("{"), 0o600)
	_, shared := found.Edits().NewFolder(person("Bea"), "shared-"+key, "Docs", "x")
	_, mine := found.Edits().NewFolder(person("ada"), "mine-"+key, "Docs", "x")
	var unreadable *problem.Unreadable
	testkit.NewCheck(t).True(errors.As(shared, &unreadable))
	testkit.NewCheck(t).True(strings.HasPrefix(mine.Error(), "the accounts cannot be saved: "))
}

func TestARenameKeepsTheShareInStep(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	paths, err := found.Edits().Rename(person("ada"), "mine-"+key, "Docs", "Papers")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Papers", strings.Join(paths, ","))
	testkit.NewCheck(t).Equal("Papers@Papers Note@note.txt", sharesIn(t, folder))
}

func TestAnEditorRenamesInsideAShare(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	paths, err := found.Edits().Rename(person("Bea"), "shared-"+key, "Docs/a.txt", "b.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/b.txt", strings.Join(paths, ","))
}

func TestASharedItemItselfCannotBeRenamed(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	_, err := found.Edits().Rename(person("Bea"), "shared-"+key, "Docs", "Mine")
	testkit.NewCheck(t).Equal("Someone shared this with you, so you cannot rename, move or delete it. You can change what is inside, or make a copy", err.Error())
}

func TestARenameNeedsAGoodFreeName(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	_, name := found.Edits().Rename(person("ada"), "mine-"+key, "Docs", "a/b")
	_, clash := found.Edits().Rename(person("ada"), "mine-"+key, "Docs", "note.txt")
	testkit.NewCheck(t).Equal("this name is not allowed", name.Error())
	testkit.NewCheck(t).Equal("an item with this name is already there", clash.Error())
	testkit.NewCheck(t).Equal("Docs@Docs Note@note.txt", sharesIn(t, folder))
}

func TestARenameWithBrokenSharesIsRefused(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte("{"), 0o600)
	_, err := found.Edits().Rename(person("ada"), "mine-"+key, "Docs", "Papers")
	testkit.NewCheck(t).True(strings.HasPrefix(err.Error(), "the accounts cannot be saved: "))
}

func TestTrashEndsSharesAndRestoreBringsItemsBack(t *testing.T) {
	found, key, root, folder := editSetUp(t, "read-write")
	paths, err := found.Edits().Trash(person("ada"), "mine-"+key, []string{"Docs", "note.txt"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs,note.txt", strings.Join(paths, ","))
	testkit.NewCheck(t).Equal("", sharesIn(t, folder))
	records, err := found.Edits().TrashList(person("ada"), "mine-"+key)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(records) == 2)
	restored, err := found.Edits().Restore(person("ada"), "mine-"+key, []string{records[0].Id})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs", strings.Join(restored, ","))
	_, err = os.Stat(filepath.Join(root, "Vaults", "ada", "Docs", "a.txt"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).NoError(found.Edits().EmptyTrash(person("ada"), "mine-"+key))
}

func TestAnEditorTrashesInsideAShare(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	paths, err := found.Edits().Trash(person("Bea"), "shared-"+key, []string{"Docs/a.txt"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Docs/a.txt", strings.Join(paths, ","))
	records, _ := found.Edits().TrashList(person("ada"), "mine-"+key)
	testkit.NewCheck(t).True(len(records) == 1)
	_, err = os.Stat(filepath.Join(root, "Vaults", "ada", ".wharf-trash"))
	testkit.NewCheck(t).NoError(err)
}

func TestTrashNeedsItemsFromOnePlace(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	_, none := found.Edits().Trash(person("ada"), "mine-"+key, nil)
	_, top := found.Edits().Trash(person("Bea"), "shared-"+key, []string{"Docs"})
	testkit.NewCheck(t).Equal("this path is not allowed", none.Error())
	testkit.NewCheck(t).True(strings.HasPrefix(top.Error(), "Someone shared this with you"))
}

func TestTrashOfItemsInTwoVaultsIsRefused(t *testing.T) {
	found, key, root, _ := editSetUpWith(t, "read-write", twoVaultShares)
	os.MkdirAll(filepath.Join(root, "Vaults", "cy", "Stuff", "x"), 0o755)
	_, err := found.Edits().Trash(person("Bea"), "shared-"+key, []string{"Docs/a.txt", "Cy/x"})
	testkit.NewCheck(t).Equal("this path is not allowed", err.Error())
}

func TestTheTrashOfASharedListIsTheirs(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	_, list := found.Edits().TrashList(person("Bea"), "shared-"+key)
	empty := found.Edits().EmptyTrash(person("Bea"), "shared-"+key)
	_, restore := found.Edits().Restore(person("Bea"), "shared-"+key, nil)
	for _, err := range []error{list, empty, restore} {
		testkit.NewCheck(t).Equal("What you delete here goes to the trash of the person who shared it", err.Error())
	}
}

func TestTheAdminListsButDoesNotEmptyADriveTrash(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	_, err := found.Edits().Trash(admin(), key, []string{"top.txt"})
	testkit.NewCheck(t).NoError(err)
	records, err := found.Edits().TrashList(admin(), key)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(records) == 1)
	testkit.NewCheck(t).Equal("Only the trash of My files can be emptied here", found.Edits().EmptyTrash(admin(), key).Error())
}

func TestARestoreWithBrokenSharesOrTrashStops(t *testing.T) {
	found, key, root, folder := editSetUp(t, "read-write")
	found.Edits().Trash(person("ada"), "mine-"+key, []string{"note.txt"})
	records, _ := found.Edits().TrashList(person("ada"), "mine-"+key)
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte("{"), 0o600)
	_, shares := found.Edits().Restore(person("ada"), "mine-"+key, []string{records[0].Id})
	testkit.NewCheck(t).True(strings.HasPrefix(shares.Error(), "the accounts cannot be saved: "))
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte(`{"shares":[]}`), 0o600)
	os.Chmod(filepath.Join(root, "Vaults", "ada"), 0o500)
	defer os.Chmod(filepath.Join(root, "Vaults", "ada"), 0o755)
	_, trash := found.Edits().Restore(person("ada"), "mine-"+key, []string{records[0].Id})
	testkit.NewCheck(t).True(trash != nil)
}

func TestOwnTrashNeedsAKnownDrive(t *testing.T) {
	found, _, _, _ := editSetUp(t, "read-write")
	_, list := found.Edits().TrashList(person("ada"), "mine-0000000000000000")
	empty := found.Edits().EmptyTrash(person("ada"), "mine-0000000000000000")
	_, restore := found.Edits().Restore(person("ada"), "mine-0000000000000000", nil)
	_, rename := found.Edits().Rename(person("ada"), "mine-0000000000000000", "a", "b")
	for _, err := range []error{list, empty, restore, rename} {
		testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
	}
}

func TestARemovedVaultHasNoTrashList(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	os.Chmod(filepath.Join(root, "Vaults"), 0o500)
	defer os.Chmod(filepath.Join(root, "Vaults"), 0o755)
	_, err := found.Edits().TrashList(person("cy"), "mine-"+key)
	testkit.NewCheck(t).True(err != nil)
}

func TestEveryChangeIsNotedForTheMirrorOfTheDrive(t *testing.T) {
	found, key, root, folder := editSetUp(t, "read-write")
	check := testkit.NewCheck(t)
	check.NoError(os.MkdirAll(filepath.Join(folder, "server-mirrors"), 0o700))
	check.NoError(os.WriteFile(filepath.Join(folder, "server-mirrors", "pairs.json"), []byte(`{"version":1,"pairs":[{"id":"pair-1","drive":"`+root+`"}]}`), 0o600))
	wish := filepath.Join(folder, "server-mirrors", "pairs", "pair-1", "wanted-changed")
	noted := func() {
		check.NoError(os.Remove(wish))
	}
	ada, mine := person("ada"), "mine-"+key
	_, err := found.Edits().NewFolder(ada, mine, "", "Made")
	check.NoError(err)
	noted()
	_, err = found.Edits().Rename(ada, mine, "Made", "Renamed")
	check.NoError(err)
	noted()
	_, err = found.Edits().Trash(ada, mine, []string{"Renamed"})
	check.NoError(err)
	noted()
	records, err := found.Edits().TrashList(ada, mine)
	check.NoError(err)
	_, err = found.Edits().Restore(ada, mine, []string{records[0].Id})
	check.NoError(err)
	noted()
	_, err = found.Uploading().Save(ada, mine, uploadTo("", "sent.txt"), sentFile(t, ""))
	check.NoError(err)
	noted()
}
