package caller_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/testkit"
)

func TestNoRouteLetsAnyoneWithAnIdentityIn(t *testing.T) {
	names, err := filepath.Glob("../../controllers/*.go")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(names) > 5)
	for _, name := range names {
		text, readErr := os.ReadFile(name)
		testkit.NewCheck(t).NoError(readErr)
		if strings.Contains(string(text), "// @SignedIn") {
			t.Fatalf("%s uses @SignedIn, which would let an app key in: use @Allow(Person, Admin)", name)
		}
	}
}
