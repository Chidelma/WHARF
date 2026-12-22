package caller_test

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/caller"
	"wharf/testkit"
)

func keyRequest(value string) *http.Request {
	request := httptest.NewRequest(http.MethodGet, "/api/settings/network", nil)
	request.Header.Set("Authorization", value)
	return request
}

func TestABearerWharfKeyIsRead(t *testing.T) {
	testkit.NewCheck(t).Equal("wharf_abc", caller.BearerKey{}.Read(keyRequest("Bearer wharf_abc")))
}

func TestAnotherBearerKeyIsNotRead(t *testing.T) {
	testkit.NewCheck(t).Equal("", caller.BearerKey{}.Read(keyRequest("Bearer abc")))
}

func TestABasicHeaderIsNotRead(t *testing.T) {
	testkit.NewCheck(t).Equal("", caller.BearerKey{}.Read(keyRequest("Basic wharf_abc")))
}

func TestAMissingKeyIsMadeOnce(t *testing.T) {
	folder := t.TempDir()
	first, err := caller.MachineKey{}.Open(folder)
	testkit.NewCheck(t).NoError(err)
	second, _ := caller.MachineKey{}.Open(folder)
	testkit.NewCheck(t).Equal(first, second)
	testkit.NewCheck(t).True(strings.HasPrefix(first, "wharf_") && len(first) == 70)
}

func TestOnlyTheOwnerCanReadTheKey(t *testing.T) {
	folder := t.TempDir()
	caller.MachineKey{}.Open(folder)
	info, _ := os.Stat(filepath.Join(folder, "admin.key"))
	testkit.NewCheck(t).True(info.Mode().Perm() == 0o600)
}

func TestAKeyMadeElsewhereIsKept(t *testing.T) {
	folder := t.TempDir()
	os.WriteFile(filepath.Join(folder, "admin.key"), []byte("wharf_given\n"), 0o600)
	key, _ := caller.MachineKey{}.Open(folder)
	testkit.NewCheck(t).Equal("wharf_given", key)
}

func TestAFileWithoutAKeyIsRefused(t *testing.T) {
	folder := t.TempDir()
	os.WriteFile(filepath.Join(folder, "admin.key"), []byte("hello"), 0o600)
	_, err := caller.MachineKey{}.Open(folder)
	testkit.NewCheck(t).Equal("admin.key does not hold a Wharf key; remove it, and Wharf makes a new one", err.Error())
}

func TestAKeyInAMissingFolderCannotBeMade(t *testing.T) {
	_, err := caller.MachineKey{}.Open(filepath.Join(t.TempDir(), "gone"))
	testkit.NewCheck(t).True(err != nil)
}

func TestAKeyThatIsAFolderCannotBeRead(t *testing.T) {
	folder := t.TempDir()
	os.Mkdir(filepath.Join(folder, "admin.key"), 0o700)
	_, err := caller.MachineKey{}.Open(folder)
	testkit.NewCheck(t).True(err != nil)
}

func TestAKeyInAClosedFolderCannotBeWritten(t *testing.T) {
	folder := t.TempDir()
	closed := filepath.Join(folder, "closed")
	os.Mkdir(closed, 0o500)
	_, err := caller.MachineKey{}.Open(closed)
	testkit.NewCheck(t).True(err != nil)
}

func TestTheRightKeyOpensTheDoor(t *testing.T) {
	folder := t.TempDir()
	key, _ := caller.MachineKey{}.Open(folder)
	who := caller.OpenKeyDoor(folder).Of(key)
	testkit.NewCheck(t).True(who.Admin && who.User() == "admin")
}

func TestAWrongKeyIsNobody(t *testing.T) {
	who := caller.OpenKeyDoor(t.TempDir()).Of("wharf_wrong")
	testkit.NewCheck(t).True(!who.Known())
}

func TestABrokenKeyFileOpensNothing(t *testing.T) {
	folder := t.TempDir()
	os.WriteFile(filepath.Join(folder, "admin.key"), []byte("hello"), 0o600)
	who := caller.OpenKeyDoor(folder).Of("hello")
	testkit.NewCheck(t).True(!who.Known())
}
