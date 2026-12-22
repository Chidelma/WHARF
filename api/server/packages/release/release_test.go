package release_test

import (
	"testing"

	"wharf/release"
	"wharf/testkit"
)

func TestTheStatusIsOk(t *testing.T) {
	testkit.NewCheck(t).Equal("ok", release.Release{}.Status())
}

func TestTheBuiltVersionWins(t *testing.T) {
	t.Setenv("WHARF_VERSION", "26.12.04.02")
	testkit.NewCheck(t).Equal("26.12.04.02", release.Release{}.Version())
}

func TestTheKnownVersionIsTheFallback(t *testing.T) {
	t.Setenv("WHARF_VERSION", "")
	testkit.NewCheck(t).Equal("0.1.0", release.Release{}.Version())
}
