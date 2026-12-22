package accounts

import (
	"fmt"
	"slices"
	"strings"
	"unicode"
	"unicode/utf8"
)

type AccountName struct{}

func (AccountName) longest() int {
	return 120
}

func (AccountName) marks() string {
	return " .-_@+'"
}

func (AccountName) deviceNames() []string {
	return []string{"con", "prn", "aux", "nul"}
}

func (AccountName) numberedDevices() []string {
	return []string{"com", "lpt"}
}

func (AccountName) numberedLength() int {
	return 4
}

func (AccountName) Key(name string) string {
	return strings.ToLower(strings.TrimSpace(name))
}

func (names AccountName) CheckNetwork(name string) (string, error) {
	trimmed := strings.TrimSpace(name)
	if !names.isUsable(trimmed) {
		return "", fmt.Errorf("the network gave the name %q, and Wharf cannot use it for a folder", trimmed)
	}
	return trimmed, nil
}

func (names AccountName) isUsable(name string) bool {
	return names.IsFolderName(name, names.longest()) && names.hasAllowedLetters(name)
}

func (names AccountName) IsFolderName(name string, most int) bool {
	length := utf8.RuneCountInString(name)
	shaped := length >= 1 && length <= most
	return shaped && names.hasLetterEnds(name) && !names.isDevice(name)
}

func (names AccountName) hasAllowedLetters(name string) bool {
	return !strings.ContainsFunc(name, func(letter rune) bool {
		return !names.isLetterOrNumber(letter) && !strings.ContainsRune(names.marks(), letter)
	})
}

func (names AccountName) hasLetterEnds(name string) bool {
	first, _ := utf8.DecodeRuneInString(name)
	last, _ := utf8.DecodeLastRuneInString(name)
	return names.isLetterOrNumber(first) && names.isLetterOrNumber(last)
}

func (AccountName) isLetterOrNumber(letter rune) bool {
	return unicode.IsLetter(letter) || unicode.IsNumber(letter)
}

func (names AccountName) isDevice(name string) bool {
	stem := strings.TrimSpace(strings.SplitN(names.Key(name), ".", 2)[0])
	return slices.Contains(names.deviceNames(), stem) || names.isNumberedDevice(stem)
}

func (names AccountName) isNumberedDevice(stem string) bool {
	numbered := slices.ContainsFunc(names.numberedDevices(), func(start string) bool {
		return strings.HasPrefix(stem, start)
	})
	return numbered && utf8.RuneCountInString(stem) == names.numberedLength()
}
