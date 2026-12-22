package mirrors

import "slices"

type MirrorStatus struct {
	State             string        `json:"state"`
	Detail            string        `json:"detail"`
	Done              uint64        `json:"done"`
	Total             uint64        `json:"total"`
	LastSyncedSeconds *int64        `json:"last_synced_seconds"`
	Summary           MirrorSummary `json:"summary"`
	Problems          []string      `json:"problems"`
	Clashes           []string      `json:"clashes"`
}

func (MirrorStatus) Starting() string {
	return "starting"
}

func (MirrorStatus) Syncing() string {
	return "syncing"
}

func (MirrorStatus) Restoring() string {
	return "restoring"
}

func (MirrorStatus) Paused() string {
	return "paused"
}

func (status MirrorStatus) Shown(paused bool) MirrorStatus {
	if paused && !status.busy() {
		status.State = status.Paused()
		status.Detail = ""
	}
	return status
}

func (status MirrorStatus) busy() bool {
	return slices.Contains([]string{status.Syncing(), status.Restoring()}, status.State)
}
