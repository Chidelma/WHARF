package sharing_test

import (
	"path/filepath"
	"testing"

	"wharf/accounts"
	"wharf/sharing"
	"wharf/testkit"
)

func TestASharedFileHasASpot(t *testing.T) {
	items, drive := setUp(t)
	spot, err := items.Spot(drive, "d1", "Bea", "Trip/day1/a.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal(filepath.Join(drive, "Vaults", "Ada"), spot.Root)
	testkit.NewCheck(t).Equal("Docs/Trip", spot.Base)
	testkit.NewCheck(t).Equal("day1/a.txt", spot.Rest)
}

func TestTheSharedListHasNoSpot(t *testing.T) {
	items, drive := setUp(t)
	_, err := items.Spot(drive, "d1", "Bea", "")
	testkit.NewCheck(t).Equal("Open one of the shared folders first. Nothing can be added next to them", err.Error())
}

func TestAnUnknownShareHasNoSpot(t *testing.T) {
	items, drive := setUp(t)
	_, err := items.Spot(drive, "d1", "Bea", "Nope/a.txt")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAViewerGetsNoWriteSpot(t *testing.T) {
	items, drive := setUp(t)
	_, err := items.WriteSpot(drive, "d1", "Bea", "Trip/day1")
	testkit.NewCheck(t).Equal("you can only view this. Ask the person who shared it for the right to edit", err.Error())
	_, err = items.WriteSpot(drive, "d1", "Bea", "Nope")
	testkit.NewCheck(t).Equal("this folder does not exist", err.Error())
}

func TestAnEditorGetsAWriteSpot(t *testing.T) {
	_, drive := setUp(t)
	shares := sharing.ShareBook{Shares: []sharing.Share{{Id: "5", Label: "Trip", Place: sharing.SharePlace{Owner: "ada", Drive: "d1", Path: "Docs/Trip"}, People: map[string]string{"bea": "edit"}}}}
	items := sharing.NewSharedItems(shares, accounts.AccountBook{Accounts: []accounts.Account{{Name: "Ada"}, {Name: "Bea"}}})
	spot, err := items.WriteSpot(drive, "d1", "Bea", "Trip/day1")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Trip/day1", spot.Shown("Docs/Trip/day1"))
}
