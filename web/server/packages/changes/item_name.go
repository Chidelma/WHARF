package changes

import (
	"slices"
	"strings"

	"wharf/problem"
)

type ItemName struct{}

func (ItemName) mostBytes() int {
	return 255
}

func (ItemName) forbidden() string {
	return "/\\\x00"
}

func (ItemName) reserved() []string {
	return []string{"", ".", "..", ".wharf-trash", ".wharf", ".wharf-drive"}
}

func (ItemName) workEndings() []string {
	return []string{".wharf-part", ".wharf-upload"}
}

func (names ItemName) Check(name string) error {
	return names.refused(names.fits(name))
}

func (names ItemName) IsWork(name string) bool {
	return names.endsWithWork(name)
}

func (names ItemName) endsWithWork(name string) bool {
	for _, ending := range names.workEndings() {
		if strings.HasSuffix(name, ending) {
			return true
		}
	}
	return false
}

func (ItemName) refused(fits bool) error {
	if !fits {
		return problem.Messages{}.BadName()
	}
	return nil
}

func (names ItemName) fits(name string) bool {
	plain := len(name) <= names.mostBytes() && !strings.ContainsAny(name, names.forbidden())
	return plain && !slices.Contains(names.reserved(), name) && !names.IsWork(name)
}
