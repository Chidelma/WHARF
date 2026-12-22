package mirrors

import (
	"cmp"
	"slices"
	"time"
)

type pairState struct {
	pair    Pair
	folder  string
	status  MirrorStatus
	changed time.Time
	now     time.Time
}

func newPairState(pair Pair, folder string, now time.Time) pairState {
	file := NewStatusFile(folder)
	return pairState{pair: pair, folder: folder, status: file.Read(), changed: file.Changed(), now: now}
}

func (state pairState) compare(other pairState) int {
	return state.changed.Compare(other.changed)
}

func (state pairState) listed(free bool, wanted bool) []pairState {
	if free && wanted {
		return []pairState{state}
	}
	return nil
}

func (state pairState) wanted() bool {
	reasons := []bool{state.asked(), state.restoring(), state.stale()}
	return slices.Contains(reasons, true)
}

func (state pairState) asked() bool {
	return slices.ContainsFunc([]string{Wishes{}.Sync(), Wishes{}.UseDrive(), Wishes{}.AllowDeletes()}, state.wished)
}

func (state pairState) wished(wish string) bool {
	return !state.wishedAt(wish).IsZero()
}

func (state pairState) wishedAt(wish string) time.Time {
	return ModifiedTime{}.Of(NewWishes(state.folder).path(wish))
}

func (state pairState) restoring() bool {
	return state.restoreDue(state.wishedAt(Wishes{}.restore()), state.waited())
}

func (state pairState) restoreDue(asked time.Time, waited bool) bool {
	fresh := state.status.State != MirrorStatus{}.Failed() || asked.After(state.changed)
	return !asked.IsZero() && (fresh || waited)
}

func (state pairState) stale() bool {
	cutOff := state.status.State == MirrorStatus{}.Syncing()
	return state.unlessPaused(state.waited(), cutOff, state.driveBack(), state.quietAfterChange())
}

func (state pairState) unlessPaused(waited bool, cutOff bool, driveBack bool, changed bool) bool {
	return !state.pair.Paused && (waited || cutOff || driveBack || changed)
}

func (pairState) quietTime() time.Duration {
	return 10 * time.Second
}

func (state pairState) quietAfterChange() bool {
	at := state.wishedAt(Wishes{}.Changed())
	return !at.IsZero() && state.now.Sub(at) >= state.quietTime()
}

func (state pairState) driveBack() bool {
	return state.status.State == MirrorStatus{}.DriveMissing() && state.driveFound()
}

func (state pairState) driveFound() bool {
	_, found := NewDriveFinder(state.pair).Find()
	return found
}

func (state pairState) waited() bool {
	minutes := cmp.Or(state.pair.CheckMinutes, state.pair.usualMinutes())
	return state.now.Sub(state.changed) >= time.Duration(minutes)*time.Minute
}
