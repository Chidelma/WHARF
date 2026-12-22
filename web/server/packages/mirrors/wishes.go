package mirrors

import (
	"os"
	"path/filepath"
)

type Wishes struct {
	folder string
}

func NewWishes(pairFolder string) Wishes {
	return Wishes{folder: pairFolder}
}

func (Wishes) Sync() string {
	return "sync"
}

func (Wishes) AllowDeletes() string {
	return "allow-deletes"
}

func (Wishes) UseDrive() string {
	return "use-drive"
}

func (wishes Wishes) path(wish string) string {
	return filepath.Join(wishes.folder, "wanted-"+wish)
}

func (wishes Wishes) Ask(wish string) error {
	err := os.MkdirAll(wishes.folder, 0o755)
	if err != nil {
		return err
	}
	return os.WriteFile(wishes.path(wish), nil, 0o600)
}

func (wishes Wishes) Take(wish string) bool {
	return os.Remove(wishes.path(wish)) == nil
}
