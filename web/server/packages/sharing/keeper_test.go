package sharing_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/drives"
	"wharf/sharing"
	"wharf/testkit"
)

func keeperSetUp(t *testing.T, shares string) (sharing.ShareKeeper, string, string, string) {
	folder := t.TempDir()
	drive := t.TempDir()
	key := drives.DriveKey{}.Of(drive)
	os.MkdirAll(filepath.Join(drive, "Vaults", "ada", "Docs", "Trip"), 0o755)
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte(strings.ReplaceAll(shares, "KEY", key)), 0o600)
	return sharing.NewShareKeeper(folder, []string{drive}), folder, drive, key
}

func tripShares() string {
	return `{"shares":[` +
		`{"id":"1","label":"Trip","place":{"owner":"ada","drive":"KEY","path":"Docs/Trip"},"people":{"bea":"edit"}},` +
		`{"id":"2","label":"Docs","place":{"owner":"ada","drive":"KEY","path":"Docs"},"people":{"bea":"view"}},` +
		`{"id":"3","label":"Other","place":{"owner":"bea","drive":"KEY","path":"Docs"},"people":{"ada":"view"}}]}`
}

func shareText(t *testing.T, folder string) string {
	book, err := sharing.ShareBook{}.Load(folder)
	testkit.NewCheck(t).NoError(err)
	parts := []string{}
	for _, share := range book.Shares {
		parts = append(parts, share.Id+":"+share.Label+"@"+share.Place.Owner+"/"+share.Place.Path)
	}
	return strings.Join(parts, " ")
}

func vault(drive string, path string) string {
	return filepath.Join(drive, "Vaults", "ada", path)
}

func TestAPlaceHoldsWhatIsInside(t *testing.T) {
	docs := sharing.NewSharePlace("Ada", "d", "Docs")
	testkit.NewCheck(t).True(docs.Holds(sharing.SharePlace{Owner: "ada", Drive: "d", Path: "Docs/Trip"}))
	testkit.NewCheck(t).True(!docs.Holds(sharing.SharePlace{Owner: "ada", Drive: "d", Path: "Docs2"}))
	testkit.NewCheck(t).True(docs.MayHold(sharing.SharePlace{Owner: "ada", Drive: "d", Path: "DOCS/x"}))
	testkit.NewCheck(t).True(!docs.MayHold(sharing.SharePlace{Owner: "bea", Drive: "d", Path: "Docs"}))
	testkit.NewCheck(t).Equal("Docs", docs.Name())
}

func TestRemovingAFolderEndsItsShares(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.Gone(vault(drive, "Docs/Trip")))
	testkit.NewCheck(t).Equal("2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
	testkit.NewCheck(t).NoError(keeper.Gone(vault(drive, "Docs")))
	testkit.NewCheck(t).Equal("3:Other@bea/Docs", shareText(t, folder))
}

func TestAPathOutsideTheVaultsChangesNothing(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.Gone(filepath.Join(drive, "Photos")))
	testkit.NewCheck(t).NoError(keeper.Gone(filepath.Join(drive, "Vaults") + "/"))
	testkit.NewCheck(t).Equal("1:Trip@ada/Docs/Trip 2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestRemovingAFolderAboveTheVaultsClosesTheDrive(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.Gone(drive))
	testkit.NewCheck(t).Equal("", shareText(t, folder))
}

func TestARenameMovesTheShareAndItsLabel(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.MakeWayWhenFree(vault(drive, "Docs/Trip"), vault(drive, "Docs/Holiday")))
	testkit.NewCheck(t).NoError(keeper.Moved(vault(drive, "Docs/Trip"), vault(drive, "Docs/Holiday")))
	testkit.NewCheck(t).Equal("1:Holiday@ada/Docs/Holiday 2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestARenameToATakenLabelGetsANumber(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.Moved(vault(drive, "Docs/Trip"), vault(drive, "Docs/Other")))
	testkit.NewCheck(t).Equal("1:Other 2@ada/Docs/Other 2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestARenameOfAParentMovesTheSharesInside(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.Moved(vault(drive, "Docs"), vault(drive, "Papers")))
	testkit.NewCheck(t).Equal("1:Trip@ada/Papers/Trip 2:Papers@ada/Papers 3:Other@bea/Docs", shareText(t, folder))
}

func TestAMoveOutOfTheVaultEndsTheShare(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.Moved(vault(drive, "Docs/Trip"), filepath.Join(drive, "Trip")))
	testkit.NewCheck(t).Equal("2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestMakingWayEndsSharesAtTheTarget(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.MakeWay(filepath.Join(drive, "elsewhere"), vault(drive, "docs")))
	testkit.NewCheck(t).Equal("3:Other@bea/Docs", shareText(t, folder))
}

func TestMakingWayIsSkippedWhenTheTargetExists(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.MakeWayWhenFree(vault(drive, "Docs/Trip"), vault(drive, "Docs")))
	testkit.NewCheck(t).Equal("1:Trip@ada/Docs/Trip 2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestMakingWayForAPlaceOutsideTheVaultsChangesNothing(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.MakeWay(vault(drive, "Docs"), filepath.Join(drive, "Photos")))
	testkit.NewCheck(t).Equal("1:Trip@ada/Docs/Trip 2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestANewItemEndsOldSharesAtItsPlace(t *testing.T) {
	stale := `{"shares":[{"id":"9","label":"Old","place":{"owner":"ada","drive":"KEY","path":"Gone/Inner"},"people":{"bea":"view"}}]}`
	keeper, folder, drive, _ := keeperSetUp(t, stale)
	testkit.NewCheck(t).NoError(keeper.NewAt(vault(drive, "Docs/New")))
	testkit.NewCheck(t).Equal("9:Old@ada/Gone/Inner", shareText(t, folder))
	testkit.NewCheck(t).NoError(keeper.NewAt(vault(drive, "Gone/Inner/x")))
	testkit.NewCheck(t).Equal("", shareText(t, folder))
}

func TestANewItemOutsideAVaultChangesNothing(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.NewAt(vault(drive, "Docs")))
	testkit.NewCheck(t).NoError(keeper.NewAt(filepath.Join(drive, "New")))
	testkit.NewCheck(t).NoError(keeper.NewAt(filepath.Join(drive, "Vaults", "cy")))
	testkit.NewCheck(t).Equal("1:Trip@ada/Docs/Trip 2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestBrokenSharesCannotBeChanged(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte("{"), 0o600)
	err := keeper.Gone(vault(drive, "Docs"))
	testkit.NewCheck(t).True(strings.HasPrefix(err.Error(), "the accounts cannot be saved: "))
}

func TestAMoveKeepingTheNameKeepsTheLabel(t *testing.T) {
	keeper, folder, drive, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(keeper.Moved(vault(drive, "Docs/Trip"), vault(drive, "Trip")))
	testkit.NewCheck(t).Equal("1:Trip@ada/Trip 2:Docs@ada/Docs 3:Other@bea/Docs", shareText(t, folder))
}

func TestForgettingAPersonDropsTheirSharesAndTheirPlaceInOthers(t *testing.T) {
	_, folder, _, _ := keeperSetUp(t, tripShares())
	testkit.NewCheck(t).NoError(sharing.NewShareFile(folder).Change(func(changes sharing.ShareChanges) {
		changes.ForgetPerson("bea")
	}))
	text := shareText(t, folder)
	testkit.NewCheck(t).True(!strings.Contains(text, "bea"))
	testkit.NewCheck(t).True(!strings.Contains(text, `"Trip"`) && !strings.Contains(text, `"Other"`))
}
