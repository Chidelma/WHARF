package browse

import (
	"slices"
	"strings"

	"wharf/archives"
)

type ItemNames struct{}

func (ItemNames) ownNames() []string {
	return []string{".wharf-trash", ".wharf", ".wharf-drive"}
}

func (ItemNames) ownEndings() []string {
	return []string{".wharf-part", ".wharf-upload"}
}

func (ItemNames) hiddenMark() string {
	return "."
}

func (names ItemNames) IsWharfs(name string) bool {
	return slices.Contains(names.ownNames(), name) || names.endsWithAny(name, names.ownEndings())
}

func (names ItemNames) Opens(name string) bool {
	return archives.ArchiveKind{}.Opens(name)
}

func (names ItemNames) Hidden(name string) bool {
	return strings.HasPrefix(name, names.hiddenMark())
}

func (ItemNames) endsWithAny(name string, endings []string) bool {
	return slices.ContainsFunc(endings, func(ending string) bool {
		return strings.HasSuffix(name, ending)
	})
}
