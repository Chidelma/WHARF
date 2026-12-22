package browse

import (
	"path/filepath"
	"strings"
)

type PathRule struct{}

func (PathRule) parent() string {
	return ".."
}

func (rule PathRule) Inside(folder string, path string) bool {
	relative, err := filepath.Rel(folder, path)
	return err == nil && relative != rule.parent() && !strings.HasPrefix(relative, rule.parent()+string(filepath.Separator))
}
