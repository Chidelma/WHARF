package sharing_test

import (
	"os"
	"path/filepath"
	"testing"

	"wharf/accounts"
	"wharf/sharing"
	"wharf/testkit"
)

func level(text string) *string {
	return &text
}

func TestTheHigherLevelWins(t *testing.T) {
	share := sharing.Share{Everyone: level("view"), People: map[string]string{"bea": "edit"}}
	testkit.NewCheck(t).Equal("edit", share.LevelFor("bea"))
	testkit.NewCheck(t).Equal("view", share.LevelFor("cy"))
}

func TestEveryoneWithEditWins(t *testing.T) {
	share := sharing.Share{Everyone: level("edit"), People: map[string]string{"bea": "view"}}
	testkit.NewCheck(t).Equal("edit", share.LevelFor("bea"))
}

func TestNobodyChosenHasNoLevel(t *testing.T) {
	testkit.NewCheck(t).Equal("", sharing.Share{People: map[string]string{"bea": "view"}}.LevelFor("cy"))
}

func TestTheParentAndLastName(t *testing.T) {
	share := sharing.Share{Place: sharing.SharePlace{Path: "Docs/Trip"}}
	testkit.NewCheck(t).Equal("Docs", share.Parent())
	testkit.NewCheck(t).Equal("Trip", share.LastName())
	top := sharing.Share{Place: sharing.SharePlace{Path: "Trip"}}
	testkit.NewCheck(t).Equal("", top.Parent())
}

func book() sharing.ShareBook {
	return sharing.ShareBook{Shares: []sharing.Share{
		{Label: "Trip", Place: sharing.SharePlace{Owner: "ada", Drive: "d1", Path: "Docs/Trip"}, People: map[string]string{"bea": "view"}},
		{Label: "Menu", Place: sharing.SharePlace{Owner: "ada", Drive: "d1", Path: "menu.txt"}, Everyone: level("edit")},
		{Label: "Other", Place: sharing.SharePlace{Owner: "ada", Drive: "d2", Path: "x"}, Everyone: level("view")},
		{Label: "Escape", Place: sharing.SharePlace{Owner: "ada", Drive: "d1", Path: "out"}, People: map[string]string{"bea": "edit"}},
		{Label: "Gone", Place: sharing.SharePlace{Owner: "zed", Drive: "d1", Path: "x"}, People: map[string]string{"bea": "edit"}},
	}}
}

func TestSharedWithKeepsTheDriveAndTheChosen(t *testing.T) {
	testkit.NewCheck(t).True(len(book().SharedWith("bea", "d1")) == 4)
	testkit.NewCheck(t).True(len(book().SharedWith("cy", "d1")) == 1)
	testkit.NewCheck(t).True(len(book().SharedWith("ada", "d1")) == 0)
}

func TestInsideFindsTheSharesOfAFolder(t *testing.T) {
	testkit.NewCheck(t).True(len(book().Inside("ada", "d1", "Docs")) == 1)
	testkit.NewCheck(t).True(len(book().Inside("ada", "d1", "")) == 2)
}

func TestAMissingSharesFileIsEmpty(t *testing.T) {
	found, err := sharing.ShareBook{}.Load(t.TempDir())
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(found.Shares) == 0)
}

func TestTheSharesFileIsRead(t *testing.T) {
	folder := t.TempDir()
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte(`{"shares":[{"id":"1","label":"Trip","place":{"owner":"ada","drive":"d1","path":"Trip"},"everyone":"view"}]}`), 0o600)
	found, err := sharing.ShareBook{}.Load(folder)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("view", found.Shares[0].LevelFor("anyone"))
}

func setUp(t *testing.T) (sharing.SharedItems, string) {
	drive := t.TempDir()
	vault := filepath.Join(drive, "Vaults", "Ada")
	os.MkdirAll(filepath.Join(vault, "Docs", "Trip", "day1"), 0o755)
	os.WriteFile(filepath.Join(vault, "menu.txt"), []byte("soup"), 0o644)
	os.WriteFile(filepath.Join(vault, "secret.txt"), []byte("x"), 0o644)
	os.Symlink(filepath.Join(vault), filepath.Join(vault, "Docs", "Trip", "back"))
	people := accounts.AccountBook{Accounts: []accounts.Account{{Name: "Ada"}, {Name: "Bea"}}}
	return sharing.NewSharedItems(book(), people), drive
}

func TestTheListShowsLabelsWithOwnerAndLevel(t *testing.T) {
	items, drive := setUp(t)
	view := items.List(drive, "d1", "Bea")
	testkit.NewCheck(t).True(len(view.Items) == 2)
	testkit.NewCheck(t).Equal("Trip", view.Items[0].Name)
	testkit.NewCheck(t).Equal("Menu", view.Items[1].Name)
	testkit.NewCheck(t).Equal("Ada", view.Shares["Trip"].Owner)
	testkit.NewCheck(t).Equal("view", view.Shares["Trip"].Level)
	testkit.NewCheck(t).True(view.Shares["Menu"].Everyone && view.ReadOnly)
}

func TestASharedFolderOpens(t *testing.T) {
	items, drive := setUp(t)
	view, err := items.Folder(drive, "d1", "Bea", "Trip")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Trip", view.Path)
	testkit.NewCheck(t).Equal("back", view.Items[0].Name)
	testkit.NewCheck(t).Equal("day1", view.Items[1].Name)
	testkit.NewCheck(t).True(view.ReadOnly)
}

func TestALinkInASharedFolderDoesNotOpenThePrivateFiles(t *testing.T) {
	items, drive := setUp(t)
	_, err := items.Folder(drive, "d1", "Bea", "Trip/back")
	testkit.NewCheck(t).Equal("this folder leads outside its drive", err.Error())
}

func TestAnUnknownLabelDoesNotExist(t *testing.T) {
	items, drive := setUp(t)
	_, err := items.Folder(drive, "d1", "Cy", "Trip")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestARemovedOwnerSharesNothing(t *testing.T) {
	items, drive := setUp(t)
	_, err := items.Folder(drive, "d1", "Bea", "Gone")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAnEditRightIsNotReadOnly(t *testing.T) {
	items, drive := setUp(t)
	os.MkdirAll(filepath.Join(drive, "Vaults", "Ada", "out"), 0o755)
	view, err := items.Folder(drive, "d1", "Bea", "Escape")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(!view.ReadOnly)
}

func TestTheOwnerSeesMarksInTheFolder(t *testing.T) {
	items, _ := setUp(t)
	marks := items.Marks("d1", "ADA", "Docs")
	testkit.NewCheck(t).Equal("edit", marks["Trip"].Level)
	testkit.NewCheck(t).Equal("", marks["Trip"].Owner)
	testkit.NewCheck(t).True(!marks["Trip"].Everyone)
}
