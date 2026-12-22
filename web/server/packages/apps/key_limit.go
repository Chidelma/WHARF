package apps

import (
	"slices"
	"strings"

	"wharf/problem"
)

type KeyLimit struct {
	Prefix   string `json:"prefix,omitempty"`
	ReadOnly bool   `json:"read_only"`
}

func (KeyLimit) mostPrefixBytes() int {
	return 512
}

func (KeyLimit) separator() string {
	return "/"
}

func (limit KeyLimit) AllowsKey(key string) bool {
	return strings.HasPrefix(key, limit.Prefix)
}

func (limit KeyLimit) Check() error {
	return limit.problemOf(limit.isPlain())
}

func (limit KeyLimit) isPlain() bool {
	short := len(limit.Prefix) <= limit.mostPrefixBytes()
	return short && !strings.HasPrefix(limit.Prefix, limit.separator()) && limit.hasPlainParts()
}

func (limit KeyLimit) hasPlainParts() bool {
	return !slices.ContainsFunc(strings.Split(limit.Prefix, limit.separator()), limit.isOddPart)
}

func (KeyLimit) isOddPart(part string) bool {
	return part == "." || part == ".." || strings.Contains(part, "\\")
}

func (KeyLimit) problemOf(plain bool) error {
	if !plain {
		return problem.Messages{}.BadPrefix()
	}
	return nil
}
