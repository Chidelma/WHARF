package computer_test

import (
	"testing"

	"wharf/computer"
	"wharf/testkit"
)

func TestTheComputerCanCheckPasswords(t *testing.T) {
	testkit.NewCheck(t).True(computer.Pam{}.Present())
}

func TestAnAccountThatDoesNotExistIsRefused(t *testing.T) {
	testkit.NewCheck(t).True(!computer.Pam{}.Check("wharf-no-such-account", "not a password"))
}
