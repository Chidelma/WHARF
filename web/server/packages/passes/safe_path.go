package passes

import (
	"slices"
	"strings"
)

type SafePath struct{}

func (path SafePath) Allows(text string) bool {
	return !strings.ContainsAny(text, path.forbidden()) && !slices.ContainsFunc(strings.Split(text, "/"), path.badSegment)
}

func (SafePath) forbidden() string {
	return "\\\x00"
}

func (SafePath) badSegment(segment string) bool {
	return slices.Contains([]string{"", ".", ".."}, segment)
}

func (SafePath) Name(text string) string {
	return text[strings.LastIndex(text, "/")+1:]
}
