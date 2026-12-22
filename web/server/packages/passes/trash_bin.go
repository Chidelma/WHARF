package passes

import (
	"strings"
	"time"
)

type TrashBin struct {
	today time.Time
}

func NewTrashBin(now time.Time) TrashBin {
	return TrashBin{today: now.UTC().Truncate(TrashBin{}.day())}
}

func (TrashBin) day() time.Duration {
	return 24 * time.Hour
}

func (TrashBin) keepDays() time.Duration {
	return 30
}

func (TrashBin) folder() string {
	return ".wharf-deleted/"
}

func (bin TrashBin) PathFor(path string) string {
	return bin.folder() + bin.today.Format(time.DateOnly) + "/" + path
}

func (bin TrashBin) Holds(path string) bool {
	return strings.HasPrefix(path+"/", bin.folder())
}

func (bin TrashBin) Expired(path string) bool {
	text, _, _ := strings.Cut(strings.TrimPrefix(path, bin.folder()), "/")
	day, err := time.Parse(time.DateOnly, text)
	return bin.Holds(path) && err == nil && bin.today.Sub(day) > bin.keepDays()*bin.day()
}
