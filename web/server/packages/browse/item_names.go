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

func (ItemNames) systemNames() []string {
	return []string{
		".fseventsd", ".Spotlight-V100", ".Trashes", ".TemporaryItems", ".DocumentRevisions-V100",
		".DS_Store", "$RECYCLE.BIN", "System Volume Information",
	}
}

func (names ItemNames) HiddenFromApps(name string) bool {
	return names.either(names.IsWharfs(name), slices.Contains(names.systemNames(), name))
}

func (ItemNames) either(wharfs bool, system bool) bool {
	return wharfs || system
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
