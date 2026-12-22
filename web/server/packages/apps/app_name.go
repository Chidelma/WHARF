package apps

import (
	"strings"

	"wharf/accounts"
	"wharf/problem"
)

type AppName struct{}

func (AppName) fewest() int {
	return 3
}

func (AppName) most() int {
	return 32
}

func (names AppName) Check(text string) (string, error) {
	name := strings.TrimSpace(text)
	return name, names.problemOf(names.fits(name))
}

func (names AppName) fits(name string) bool {
	long := len(name) >= names.fewest() && !strings.ContainsFunc(name, names.isOddLetter)
	return long && accounts.AccountName{}.IsFolderName(name, names.most())
}

func (AppName) isOddLetter(letter rune) bool {
	small := letter >= 'a' && letter <= 'z'
	digit := letter >= '0' && letter <= '9'
	return !small && !digit && letter != '-'
}

func (AppName) problemOf(fits bool) error {
	if !fits {
		return problem.Messages{}.BadAppName()
	}
	return nil
}
