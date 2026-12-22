package apps_test

import (
	"net/netip"
	"os"
	"path/filepath"
	"testing"

	"wharf/apps"
	"wharf/testkit"
)

func TestARefusedAddressShowsInTheReportUntilItIsAllowed(t *testing.T) {
	set := newRig(t, "")
	set.add(t, "music")
	book := apps.NewRefusalBook(set.folder)
	book.Note("music", apps.Refusal{Address: "203.0.113.9", At: 7})
	check := testkit.NewCheck(t)
	refused := set.report(t).Apps[0].Refused
	check.True(refused != nil && refused.At == 7)
	check.Equal("203.0.113.9", refused.Address)
	_, err := set.board.SetAllow("music", []string{"203.0.113.0/24"})
	check.NoError(err)
	check.True(set.report(t).Apps[0].Refused == nil)
}

func TestTheRefusalOfARemovedAppIsForgotten(t *testing.T) {
	set := newRig(t, "")
	set.add(t, "music")
	book := apps.NewRefusalBook(set.folder)
	book.Note("music", apps.Refusal{Address: "203.0.113.9"})
	_, err := set.board.Remove("music")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(book.Last("music") == nil)
}

func TestARefusalThatCannotBeKeptIsOnlyLogged(t *testing.T) {
	folder := t.TempDir()
	testkit.NewCheck(t).NoError(os.Mkdir(filepath.Join(folder, "app_refusals.json"), 0o700))
	book := apps.NewRefusalBook(folder)
	book.Note("music", apps.Refusal{Address: "203.0.113.9"})
	testkit.NewCheck(t).True(book.Last("music") == nil)
}

func TestAnAppAdmitsTheAddressesItAllows(t *testing.T) {
	app := apps.App{Allow: []string{"10.0.0.0/8"}}
	check := testkit.NewCheck(t)
	check.True(app.Admits(netip.MustParseAddr("10.1.2.3")))
	check.True(!app.Admits(netip.MustParseAddr("192.0.2.1")) && !app.Admits(netip.Addr{}))
	check.True(!apps.App{Allow: []string{"nonsense"}}.Admits(netip.MustParseAddr("10.1.2.3")))
}

func TestEveryKeyOfAnAppIsFound(t *testing.T) {
	limit := apps.KeyLimit{Prefix: "one/", ReadOnly: true}
	book := apps.AppBook{Apps: []apps.App{{Name: "music", AccessKey: "a", SecretKey: "b", Keys: []apps.LimitedKey{{AccessKey: "c", SecretKey: "d", KeyLimit: limit}}}}}
	check := testkit.NewCheck(t)
	whole, found := book.Pass("a")
	check.True(found && whole.Limit.AllowsKey("two"))
	part, found := book.Pass("c")
	check.True(found && part.Limit.AllowsKey("one/x") && !part.Limit.AllowsKey("two"))
	check.Equal("d", part.SecretKey)
	_, found = book.Pass("z")
	check.True(!found)
}
