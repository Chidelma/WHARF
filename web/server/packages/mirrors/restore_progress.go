package mirrors

import "time"

type restoreProgress struct {
	show  func(done uint64, total uint64)
	every time.Duration
	last  time.Time
}

func (progress *restoreProgress) note(done uint64, total uint64) {
	if time.Since(progress.last) >= progress.every {
		progress.last = time.Now()
		progress.show(done, total)
	}
}
