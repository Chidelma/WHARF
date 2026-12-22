package preview

import "strings"

type FileRoot struct{}

func (FileRoot) Folder() string {
	return "/"
}

func (roots FileRoot) Inside(real string, failure error) string {
	if failure != nil {
		return ""
	}
	return strings.TrimPrefix(real, roots.Folder())
}
