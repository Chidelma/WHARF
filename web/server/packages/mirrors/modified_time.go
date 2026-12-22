package mirrors

import (
	"os"
	"time"
)

type ModifiedTime struct{}

func (ModifiedTime) Of(path string) time.Time {
	info, err := os.Stat(path)
	if err != nil {
		return time.Time{}
	}
	return info.ModTime()
}
