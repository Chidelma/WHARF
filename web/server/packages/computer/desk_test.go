package computer_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/computer"
	"wharf/testkit"
)

func configured(t *testing.T) {
	path := filepath.Join(t.TempDir(), "server.json")
	testkit.NewCheck(t).NoError(os.WriteFile(path, []byte("{}"), 0o644))
	t.Setenv("WHARF_CONFIG", path)
}

func TestSigningInAnswersWithTheCookieAndSigningOutEndsIt(t *testing.T) {
	configured(t)
	desk := computer.NewDesk(fixed())
	signedIn, err := desk.SignIn(visit(), "kestrel", rightWord)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(signedIn.StatusCode == 204 && strings.HasPrefix(signedIn.Header.Get("Set-Cookie"), "wharf_session="))
	signedOut, err := desk.SignOut(visit())
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(strings.Contains(signedOut.Header.Get("Set-Cookie"), "Max-Age=0"))
}

func TestARefusedSignInHasNoAnswer(t *testing.T) {
	configured(t)
	answer, err := computer.NewDesk(fixed()).SignIn(visit(), "kestrel", "guess")
	testkit.NewCheck(t).True(answer == nil && err != nil)
}

func TestWithoutSettingsNothingHappens(t *testing.T) {
	t.Setenv("WHARF_CONFIG", "")
	_, signIn := computer.OpenDesk().SignIn(visit(), "kestrel", "guess")
	_, signOut := computer.OpenDesk().SignOut(visit())
	testkit.NewCheck(t).True(signIn != nil && signOut != nil)
}
