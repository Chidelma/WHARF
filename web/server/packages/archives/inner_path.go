package archives

import (
	"slices"
	"strings"
)

type InnerPath struct{}

func (InnerPath) up() string {
	return ".."
}

func (InnerPath) separators() string {
	return "/\\"
}

func (InnerPath) here() []string {
	return []string{"", "."}
}

func (paths InnerPath) Clean(name string) (string, bool) {
	parts := paths.kept(strings.FieldsFunc(name, paths.isSeparator))
	return strings.Join(parts, "/"), paths.safe(parts)
}

func (paths InnerPath) ParentAndName(path string) (string, string) {
	end := strings.LastIndex(path, "/")
	return path[:max(end, 0)], path[end+1:]
}

func (paths InnerPath) isSeparator(letter rune) bool {
	return strings.ContainsRune(paths.separators(), letter)
}

func (paths InnerPath) kept(parts []string) []string {
	return slices.DeleteFunc(parts, paths.isHere)
}

func (paths InnerPath) isHere(part string) bool {
	return slices.Contains(paths.here(), part)
}

func (paths InnerPath) safe(parts []string) bool {
	return len(parts) > 0 && !slices.ContainsFunc(parts, paths.bad)
}

func (paths InnerPath) bad(part string) bool {
	return part == paths.up() || strings.ContainsRune(part, 0)
}
