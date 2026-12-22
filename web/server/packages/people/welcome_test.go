package people_test

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/accounts"
	"wharf/caller"
	"wharf/people"
	"wharf/settings"
	"wharf/testkit"
)

func setUp(t *testing.T, open bool) (people.Welcome, string, string) {
	drive := t.TempDir()
	folder := t.TempDir()
	found := settings.ServerSettings{SharedDrives: []settings.SharedDrive{{Path: drive, Access: "read-write"}}, Folder: folder}
	if open {
		found.People = settings.PeopleSetup{Drives: []string{drive}}
	}
	return people.NewWelcome(found, []string{drive}), drive, folder
}

func TestTheFirstVisitMakesTheVault(t *testing.T) {
	welcome, drive, _ := setUp(t, true)
	who := welcome.Of(caller.Who{Name: " ADA "})
	testkit.NewCheck(t).Equal("ADA", who.Name)
	info, err := os.Stat(filepath.Join(drive, "Vaults", "ADA"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(info.IsDir())
}

func TestASecondDeviceKeepsTheFirstName(t *testing.T) {
	welcome, _, folder := setUp(t, true)
	welcome.Of(caller.Who{Name: "ADA"})
	who := welcome.Of(caller.Who{Name: "ada"})
	book, _ := accounts.NewAccountStore(folder).Book()
	testkit.NewCheck(t).Equal("ADA", who.Name)
	testkit.NewCheck(t).True(len(book.Accounts) == 1)
}

func TestANameThatIsAPathMakesNothing(t *testing.T) {
	welcome, drive, _ := setUp(t, true)
	who := welcome.Of(caller.Who{Name: "../ada"})
	testkit.NewCheck(t).True(strings.Contains(who.Problem, "../ada"))
	testkit.NewCheck(t).True(!who.Known())
	_, err := os.Stat(filepath.Join(drive, "Vaults"))
	testkit.NewCheck(t).True(os.IsNotExist(err))
}

func TestAVisitBeforeTheVaultsAreChosenSaysWhy(t *testing.T) {
	welcome, _, _ := setUp(t, false)
	who := welcome.Of(caller.Who{Name: "ada"})
	testkit.NewCheck(t).Equal("new vaults cannot be made on this server yet, ask the person who runs it", who.Problem)
}

func TestAnAdminAccountStaysAnAdmin(t *testing.T) {
	welcome, _, folder := setUp(t, true)
	os.WriteFile(filepath.Join(folder, "accounts.json"), []byte(`{"accounts":[{"name":"Ada","admin":true}]}`), 0o600)
	who := welcome.Of(caller.Who{Name: "ada"})
	testkit.NewCheck(t).True(who.Admin)
	testkit.NewCheck(t).Equal("Ada", who.Name)
}

func TestTheAdminByAddressIsLeftAlone(t *testing.T) {
	welcome, _, _ := setUp(t, true)
	testkit.NewCheck(t).True(welcome.Of(caller.Who{Admin: true}).Admin)
}

func TestNobodyStaysNobody(t *testing.T) {
	welcome, _, _ := setUp(t, true)
	testkit.NewCheck(t).True(!welcome.Of(caller.Who{}).Known())
}

func TestMissingSettingsGiveAProblem(t *testing.T) {
	t.Setenv("WHARF_CONFIG", "")
	who := people.FromRequest(httptest.NewRequest(http.MethodGet, "/api/session", nil))
	testkit.NewCheck(t).Equal("WHARF_CONFIG does not name the settings file (server.json)", who.Problem)
}

func TestSettingsFromTheFileFindTheAdmin(t *testing.T) {
	path := filepath.Join(t.TempDir(), "server.json")
	os.WriteFile(path, []byte(`{"admin_from":["127.0.0.1"]}`), 0o600)
	t.Setenv("WHARF_CONFIG", path)
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.RemoteAddr = "127.0.0.1:5000"
	testkit.NewCheck(t).True(people.FromRequest(request).Admin)
}

func keySettings(t *testing.T) string {
	folder := t.TempDir()
	path := filepath.Join(folder, "server.json")
	os.WriteFile(path, []byte(`{"admin_from":["127.0.0.1"]}`), 0o600)
	os.WriteFile(filepath.Join(folder, "admin.key"), []byte("wharf_right\n"), 0o600)
	t.Setenv("WHARF_CONFIG", path)
	return path
}

func TestTheAdminKeyOpensFromAnyAddress(t *testing.T) {
	keySettings(t)
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.RemoteAddr = "192.168.1.7:5000"
	request.Header.Set("Authorization", "Bearer wharf_right")
	testkit.NewCheck(t).True(people.FromRequest(request).Admin)
}

func TestAWrongKeyIsRefusedOnTheServerItself(t *testing.T) {
	keySettings(t)
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	request.RemoteAddr = "127.0.0.1:5000"
	request.Header.Set("Authorization", "Bearer wharf_wrong")
	testkit.NewCheck(t).True(!people.FromRequest(request).Known())
}
