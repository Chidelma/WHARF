package caller_test

import (
	"testing"

	"wharf/caller"
	"wharf/testkit"
)

func TestAnAppKeyHasItsOwnRole(t *testing.T) {
	who := caller.Who{Name: "demo", Key: true}
	check := testkit.NewCheck(t)
	check.True(who.Known() && len(who.Roles()) == 1)
	check.Equal("S3Key", who.Roles()[0])
	check.Equal("demo", who.User())
}
