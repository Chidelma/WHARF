package browse

import (
	"slices"
	"strings"

	"wharf/problem"
)

type RelativePath struct{}

func (RelativePath) forbiddenLetters() string {
	return "\\\x00"
}

func (RelativePath) forbiddenParts() []string {
	return []string{"", ".", ".."}
}

func (paths RelativePath) Check(path string) error {
	if path == "" {
		return nil
	}
	return paths.checkParts(path)
}

func (paths RelativePath) checkParts(path string) error {
	parts := strings.Split(path, "/")
	broken := strings.ContainsAny(path, paths.forbiddenLetters()) || slices.ContainsFunc(parts, paths.isForbidden)
	if broken {
		return problem.Messages{}.BadPath()
	}
	return nil
}

func (paths RelativePath) isForbidden(part string) bool {
	return slices.Contains(paths.forbiddenParts(), part)
}
