package sharing

import (
	"slices"

	"wharf/problem"
)

type SharingPaths struct{}

func (SharingPaths) most() int {
	return 10000
}

func (paths SharingPaths) Check(chosen []string) ([]string, error) {
	unique := slices.Compact(slices.Sorted(slices.Values(chosen)))
	return unique, paths.count(len(unique))
}

func (paths SharingPaths) count(count int) error {
	switch {
	case count == 0:
		return problem.Messages{}.BadPath()
	case count > paths.most():
		return problem.Messages{}.TooManyShares()
	}
	return nil
}
