package passes

import (
	"io/fs"
	"unicode/utf8"
)

type SkipReason struct{}

func (SkipReason) Of(path string, mode fs.FileMode) string {
	switch {
	case !utf8.ValidString(path):
		return "the name is not valid Unicode"
	case !(SafePath{}).Allows(path):
		return "the name has a backslash or another unsafe part"
	case mode&fs.ModeSymlink != 0:
		return "links are not synced"
	case !mode.IsDir() && !mode.IsRegular():
		return "only ordinary files are synced"
	}
	return ""
}
