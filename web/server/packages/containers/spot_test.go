package containers_test

import (
	"testing"

	"wharf/containers"
	"wharf/testkit"
)

func TestASpotJoinsItsParts(t *testing.T) {
	spot := containers.Spot{Root: "/v/ada", Base: "Docs", Rest: "Trip", Label: "Docs"}
	testkit.NewCheck(t).Equal("Docs/Trip", spot.Path())
	testkit.NewCheck(t).Equal("/v/ada/Docs/Trip", spot.Full())
	testkit.NewCheck(t).True(!spot.IsTop())
	testkit.NewCheck(t).Equal("Docs/Trip/.hidden", spot.Shown("Docs/Trip/.hidden"))
}

func TestTheTopOfAShareIsTheSharedItem(t *testing.T) {
	spot := containers.Spot{Root: "/v/ada", Base: "Docs/Trip", Label: "Trip"}
	testkit.NewCheck(t).True(spot.IsTop())
	testkit.NewCheck(t).Equal("Trip", spot.Shown("Docs/Trip"))
}

func TestAPlainSpotShowsItsPath(t *testing.T) {
	spot := containers.Spot{Root: "/drive", Rest: "a/b"}
	testkit.NewCheck(t).Equal("a/b", spot.Shown("a/b"))
	testkit.NewCheck(t).True(!spot.IsTop())
}
