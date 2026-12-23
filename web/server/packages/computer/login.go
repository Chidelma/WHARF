package computer

import (
	"os"
	"os/user"
	"slices"
	"strconv"
	"strings"
)

type Login struct {
	user  string
	check func(string, string) bool
}

func NewLogin(account string, check func(string, string) bool) Login {
	return Login{user: account, check: check}
}

func SystemLogin() Login {
	return Login{}.of(user.LookupId(strconv.Itoa(os.Geteuid())))
}

func (Login) containerVariable() string {
	return "WHARF_IN_CONTAINER"
}

func (login Login) of(account *user.User, err error) Login {
	if err != nil {
		return Login{}
	}
	return login.unlessContained(account.Username)
}

func (login Login) unlessContained(account string) Login {
	pam := Pam{}
	_, contained := os.LookupEnv(login.containerVariable())
	if contained || !pam.Present() {
		return Login{}
	}
	return NewLogin(account, pam.Check)
}

func (login Login) IsOn() bool {
	return login.user != ""
}

func (login Login) Matches(name string, password string) bool {
	return login.fits(strings.TrimSpace(name), password)
}

func (login Login) fits(name string, password string) bool {
	if !login.usable(name, password) {
		return false
	}
	return login.check(login.user, password)
}

func (login Login) usable(name string, password string) bool {
	return !slices.Contains([]bool{login.IsOn(), name == login.user, password != "", !strings.ContainsRune(password, 0)}, false)
}
