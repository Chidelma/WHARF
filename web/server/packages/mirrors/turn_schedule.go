package mirrors

import (
	"errors"
	"slices"
	"time"

	"wharf/changes"
	"wharf/settings"
)

type TurnSchedule struct {
	book PairBook
	now  time.Time
}

func NewTurnSchedule(settingsFolder string, now time.Time) TurnSchedule {
	return TurnSchedule{book: NewPairBook(settingsFolder), now: now}
}

func OpenTurnSchedule() (TurnSchedule, error) {
	found, err := settings.FromEnvironment()
	return NewTurnSchedule(found.Folder, time.Now()), err
}

func (schedule TurnSchedule) Next() (string, error) {
	pairs, readFailure := schedule.book.Pairs()
	due, lockFailure := schedule.dueAmong(pairs)
	slices.SortStableFunc(due, pairState.compare)
	return schedule.firstId(due), errors.Join(readFailure, lockFailure)
}

func (schedule TurnSchedule) dueAmong(pairs []Pair) ([]pairState, error) {
	due := []pairState{}
	failures := []error{}
	for _, pair := range pairs {
		found, err := schedule.dueOf(pair)
		due = append(due, found...)
		failures = append(failures, err)
	}
	return due, errors.Join(failures...)
}

func (schedule TurnSchedule) dueOf(pair Pair) ([]pairState, error) {
	state := newPairState(pair, schedule.book.PairFolder(pair.Id), schedule.now)
	free, err := schedule.free(state.folder)
	return state.listed(free, state.wanted()), err
}

func (TurnSchedule) free(folder string) (bool, error) {
	free := false
	err := changes.LocalLock{}.For(folder).HoldIfFree(func() error {
		free = true
		return nil
	})
	return free, err
}

func (TurnSchedule) firstId(due []pairState) string {
	if len(due) == 0 {
		return ""
	}
	return due[0].pair.Id
}
