package browse

import (
	"slices"
	"strings"
)

type ItemNames struct{}

func (ItemNames) ownNames() []string {
	return []string{".wharf-trash", ".wharf", ".wharf-drive"}
}

func (ItemNames) ownEndings() []string {
	return []string{".wharf-part", ".wharf-upload"}
}

func (ItemNames) openingEndings() []string {
	return []string{
		".zip", ".7z", ".tar", ".tar.gz", ".tgz", ".tar.bz2", ".tbz2", ".tar.xz", ".txz", ".tar.zst", ".tzst",
		".dmg", ".iso", ".img", ".raw", ".cdr", ".sparseimage", ".sparsebundle", ".qcow2", ".vmdk", ".vdi", ".vhd", ".vhdx",
	}
}

func (ItemNames) hiddenMark() string {
	return "."
}

func (names ItemNames) IsWharfs(name string) bool {
	return slices.Contains(names.ownNames(), name) || names.endsWithAny(name, names.ownEndings())
}

func (names ItemNames) Opens(name string) bool {
	return names.endsWithAny(strings.ToLower(name), names.openingEndings())
}

func (names ItemNames) Hidden(name string) bool {
	return strings.HasPrefix(name, names.hiddenMark())
}

func (ItemNames) endsWithAny(name string, endings []string) bool {
	return slices.ContainsFunc(endings, func(ending string) bool {
		return strings.HasSuffix(name, ending)
	})
}
