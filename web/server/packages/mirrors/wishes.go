package mirrors

import (
	"os"
	"path/filepath"

	"wharf/accounts"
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

func (Wishes) Changed() string {
	return "changed"
}

func (Wishes) restore() string {
	return "restore.json"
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

func (wishes Wishes) AskRestore(wish RestoreWish) error {
	return accounts.NewPrivateFile(wishes.path(wishes.restore())).Write(wish)
}

func (wishes Wishes) Restore() (RestoreWish, bool) {
	wish := RestoreWish{}
	err := accounts.NewPrivateFile(wishes.path(wishes.restore())).Read(&wish)
	return wish, err == nil && wish.Drive != "" && wish.DriveId != ""
}

func (wishes Wishes) DropRestore(wish RestoreWish) {
	now, _ := wishes.Restore()
	if now == wish {
		wishes.Take(wishes.restore())
	}
}
