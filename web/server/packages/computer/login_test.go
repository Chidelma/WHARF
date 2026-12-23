package computer

import (
	"errors"
	"testing"

	"wharf/testkit"
)

func fixedLogin() Login {
	return NewLogin("kestrel", func(account string, password string) bool {
		return account == "kestrel" && password == "the right word"
	})
}

func TestTheNameAndThePasswordOfTheAccountAreAccepted(t *testing.T) {
	testkit.NewCheck(t).True(fixedLogin().Matches(" kestrel ", "the right word"))
}

func TestAnotherNameOrPasswordIsRefused(t *testing.T) {
	login := fixedLogin()
	testkit.NewCheck(t).True(!login.Matches("root", "the right word"))
	testkit.NewCheck(t).True(!login.Matches("kestrel", "a wrong word"))
}

func TestAnEmptyPasswordIsRefusedBeforeTheComputerIsAsked(t *testing.T) {
	login := NewLogin("kestrel", func(string, string) bool { return true })
	testkit.NewCheck(t).True(!login.Matches("kestrel", ""))
}

func TestAPasswordWithAZeroByteIsRefusedBeforeTheComputerIsAsked(t *testing.T) {
	login := NewLogin("kestrel", func(string, string) bool { return true })
	testkit.NewCheck(t).True(!login.Matches("kestrel", "the right word\x00more"))
}

func TestALoginThatIsOffRefusesEveryone(t *testing.T) {
	testkit.NewCheck(t).True(!(Login{}).IsOn())
	testkit.NewCheck(t).True(!(Login{}).Matches("", ""))
}

func TestTheComputerAccountIsOnOutsideAContainer(t *testing.T) {
	testkit.NewCheck(t).True(SystemLogin().IsOn())
}

func TestTheSignInIsOffInAContainer(t *testing.T) {
	t.Setenv("WHARF_IN_CONTAINER", "1")
	testkit.NewCheck(t).True(!SystemLogin().IsOn())
}

func TestAnUnknownAccountTurnsTheSignInOff(t *testing.T) {
	testkit.NewCheck(t).True(!(Login{}).of(nil, errors.New("no such user")).IsOn())
}
