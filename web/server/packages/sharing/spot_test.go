package sharing_test

import (
	"path/filepath"
	"testing"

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
