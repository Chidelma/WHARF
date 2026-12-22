package passes

import (
	"slices"
	"strings"
)

type IgnoreRules struct {
	names    []string
	prefixes []string
	suffixes []string
}

func UsualRules() IgnoreRules {
	return IgnoreRules{names: IgnoreRules{}.usualNames(), prefixes: []string{"~$", ".~", "._"}, suffixes: IgnoreRules{}.usualSuffixes()}
}

func (IgnoreRules) usualNames() []string {
	return []string{
		".git", ".hg", ".svn", "node_modules", "__pycache__", ".venv", ".gradle", ".tox",
		".DS_Store", ".AppleDouble", ".Spotlight-V100", ".Trashes", ".fseventsd", ".TemporaryItems",
		".DocumentRevisions-V100", "Thumbs.db", "desktop.ini", "$RECYCLE.BIN", "System Volume Information",
		".Trash-1000", ".directory", "Icon\r", ".tmp.driveupload", ".tmp.drivedownload",
	}
}

func (IgnoreRules) usualSuffixes() []string {
	return []string{".wharf-part", ".swp", ".crdownload", ".download", ".part", ".partial", ".tmp", ".temp", ".~tmp", ".opdownload"}
}

func (IgnoreRules) temporaryLength() int {
	return 8
}

func (rules IgnoreRules) With(names []string, suffixes []string) IgnoreRules {
	return IgnoreRules{names: slices.Concat(rules.names, names), prefixes: rules.prefixes, suffixes: slices.Concat(rules.suffixes, suffixes)}
}

func (rules IgnoreRules) IgnoresName(name string) bool {
	return slices.Contains(rules.names, name) || rules.hasPrefix(name) || rules.hasSuffix(name)
}

func (rules IgnoreRules) IgnoresPath(path string) bool {
	return slices.ContainsFunc(strings.Split(path, "/"), rules.IgnoresName) || rules.IsTemporaryName(SafePath{}.Name(path))
}

func (rules IgnoreRules) IsTemporaryName(name string) bool {
	return len(name) == rules.temporaryLength() && strings.Trim(name, "0123456789abcdefABCDEF") == "" && strings.ContainsAny(name, "abcdefABCDEF")
}

func (rules IgnoreRules) hasPrefix(name string) bool {
	return slices.ContainsFunc(rules.prefixes, func(prefix string) bool {
		return strings.HasPrefix(name, prefix)
	})
}

func (rules IgnoreRules) hasSuffix(name string) bool {
	lower := strings.ToLower(name)
	return slices.ContainsFunc(rules.suffixes, func(suffix string) bool {
		return strings.HasSuffix(lower, suffix)
	})
}
