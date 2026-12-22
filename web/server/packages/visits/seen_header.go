package visits

import (
	"slices"
	"strings"
)

type SeenHeader struct {
	Name  string `json:"name"`
	Value string `json:"value"`
}

func (SeenHeader) hidden() string {
	return "(hidden, because it looks like a secret)"
}

func (SeenHeader) longest() int {
	return 100
}

func (SeenHeader) secretWords() []string {
	return []string{"token", "jwt", "secret", "key", "assertion", "signature"}
}

func NewSeenHeader(name string, value string) SeenHeader {
	lower := strings.ToLower(name)
	return SeenHeader{Name: lower, Value: SeenHeader{}.shown(lower, value)}
}

func (header SeenHeader) shown(name string, value string) string {
	if header.isPlain(name, value) {
		return value
	}
	return header.hidden()
}

func (header SeenHeader) isPlain(name string, value string) bool {
	return len(value) <= header.longest() && !header.namesSecret(name) && header.isVisible(value)
}

func (header SeenHeader) namesSecret(name string) bool {
	return slices.ContainsFunc(header.secretWords(), func(word string) bool {
		return strings.Contains(name, word)
	})
}

func (header SeenHeader) isVisible(value string) bool {
	return strings.IndexFunc(value, header.isNotVisible) < 0
}

func (SeenHeader) isNotVisible(letter rune) bool {
	return letter != '\t' && (letter < ' ' || letter > '~')
}
