package changes

import "path/filepath"

type ItemPath struct {
	Root     string
	Parent   string
	Name     string
	Relative string
}

func (item ItemPath) Full() string {
	return filepath.Join(item.Parent, item.Name)
}
