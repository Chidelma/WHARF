package mirrors

import (
	"context"
	"errors"
	"path/filepath"
	"time"

	"wharf/buckets"
	"wharf/changes"
	"wharf/passes"
	"wharf/problem"
	"wharf/remote"
)

type MirrorTurn struct {
	book    PairBook
	buckets buckets.BucketBoard
	pair    Pair
}

func (board MirrorBoard) Turn(id string) (MirrorTurn, error) {
	pair, _, err := board.book.current(Pair{Id: id})
	return MirrorTurn{book: board.book, buckets: board.buckets, pair: pair}, board.book.firstOf(err, board.known(pair))
}

func (MirrorBoard) known(pair Pair) error {
	if pair.Id == "" {
		return problem.MirrorMessages{}.UnknownMirror()
	}
	return nil
}

func (turn MirrorTurn) Run(waiting context.Context) error {
	return changes.LocalLock{}.For(turn.book.PairFolder(turn.pair.Id)).HoldIfFree(func() error {
		return turn.restoredOr(waiting, turn.taken())
	})
}

func (turn MirrorTurn) taken() bool {
	wishes := NewWishes(turn.book.PairFolder(turn.pair.Id))
	wishes.Take(wishes.Sync())
	wishes.Take(wishes.Changed())
	wishes.Take(wishes.UseDrive())
	return wishes.Take(wishes.AllowDeletes())
}

func (turn MirrorTurn) restoredOr(waiting context.Context, allowed bool) error {
	wish, wanted := NewWishes(turn.book.PairFolder(turn.pair.Id)).Restore()
	if wanted {
		return MirrorRestore{turn: turn, wish: wish}.Run(waiting)
	}
	return turn.unlessPaused(waiting, allowed)
}

func (turn MirrorTurn) unlessPaused(waiting context.Context, allowed bool) error {
	if turn.pair.Paused {
		return nil
	}
	return turn.whenConnected(waiting, allowed)
}

func (turn MirrorTurn) whenConnected(waiting context.Context, allowed bool) error {
	drive, found := NewDriveFinder(turn.pair).Find()
	if !found {
		return turn.show(MirrorStatus{}.DriveMissing(), "")
	}
	turn.pair.Drive = drive
	err := turn.followed()
	if err != nil {
		return err
	}
	return turn.whenOurs(waiting, allowed)
}

func (turn MirrorTurn) followed() error {
	pair, same, err := turn.book.current(turn.pair)
	if err != nil || !same || pair.Drive == turn.pair.Drive {
		return err
	}
	return turn.book.ChangePair(turn.pair.Id, func(saved *Pair) error {
		saved.Drive = turn.pair.Drive
		return nil
	})
}

func (turn MirrorTurn) whenOurs(waiting context.Context, allowed bool) error {
	store := turn.buckets.StoreOf(turn.pair.Connected())
	err := MirrorMaker{}.firstProblem([]func() error{
		func() error { return MirrorMaker{buckets: turn.buckets}.knownProfile(turn.pair.Profile) },
		func() error { return NewBucketClaim(store, turn.pair).Check() },
	})
	if err != nil {
		return turn.show(MirrorStatus{}.Failed(), err.Error())
	}
	return turn.copied(waiting, store, allowed)
}

func (turn MirrorTurn) copied(waiting context.Context, store remote.Store, allowed bool) error {
	before := turn.status().Read()
	err := turn.show(MirrorStatus{}.Syncing(), "")
	if err != nil {
		return err
	}
	going, stop := pairWatch{book: turn.book, pair: turn.pair, every: time.Second}.start(waiting)
	defer stop()
	report, err := turn.pass(going, store, allowed).Run(going)
	return turn.save(turn.outcome(going, before, report, err))
}

func (turn MirrorTurn) pass(going context.Context, store remote.Store, allowed bool) passes.SyncPass {
	return passes.SyncPass{
		Root: turn.pair.Drive, Files: store.Files(going), Rules: turn.pair.Rules(), AllowDeletes: allowed, Now: time.Now(), Present: turn.present,
		Record: passes.NewRecordFile(filepath.Join(turn.book.PairFolder(turn.pair.Id), "sync-record.jsonl")),
	}
}

func (turn MirrorTurn) present() error {
	if !NewDriveFinder(turn.pair).Marked(turn.pair.Drive) {
		return problem.MirrorMessages{}.DriveMissing(turn.pair.Drive)
	}
	return nil
}

func (MirrorTurn) outcome(going context.Context, before MirrorStatus, report passes.PassReport, err error) MirrorStatus {
	var many *passes.TooManyDeletes
	switch {
	case going.Err() != nil:
		return before
	case errors.As(err, &many):
		return before.In(before.NeedsApproval(), err.Error())
	case err != nil:
		return before.In(before.Failed(), err.Error())
	}
	return before.Finished(report, time.Now())
}

func (turn MirrorTurn) status() StatusFile {
	return NewStatusFile(turn.book.PairFolder(turn.pair.Id))
}

func (turn MirrorTurn) show(state string, detail string) error {
	return turn.save(turn.status().Read().In(state, detail))
}

func (turn MirrorTurn) save(status MirrorStatus) error {
	return turn.book.WhileSame(turn.pair, func() error {
		return turn.book.saved(turn.status().Write(status))
	})
}
