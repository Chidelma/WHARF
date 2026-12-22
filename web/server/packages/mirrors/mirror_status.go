package mirrors

import (
	"slices"
	"time"

	"wharf/passes"
)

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

func (MirrorStatus) Idle() string {
	return "idle"
}

func (MirrorStatus) DriveMissing() string {
	return "drive_missing"
}

func (MirrorStatus) NeedsApproval() string {
	return "needs_approval"
}

func (MirrorStatus) Failed() string {
	return "failed"
}

func (status MirrorStatus) In(state string, detail string) MirrorStatus {
	status.State = state
	status.Detail = detail
	status.Done = 0
	status.Total = 0
	return status
}

func (status MirrorStatus) RestoringAt(done uint64, total uint64) MirrorStatus {
	status = status.In(status.Restoring(), "")
	status.Done = done
	status.Total = total
	return status
}

func (status MirrorStatus) Finished(report passes.PassReport, now time.Time) MirrorStatus {
	seconds := now.Unix()
	return MirrorStatus{
		State: status.Idle(), LastSyncedSeconds: &seconds, Problems: report.Failed, Clashes: report.Clashes,
		Summary: MirrorSummary{Uploaded: report.Uploaded, Deleted: report.Trashed, Matched: report.Matched, Failed: uint64(len(report.Failed))},
	}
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
