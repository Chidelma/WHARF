package mirrors

import (
	"context"
	"os"
	"path/filepath"
	"time"

	"wharf/passes"
	"wharf/problem"
	"wharf/remote"
)

type MirrorRestore struct {
	turn MirrorTurn
	wish RestoreWish
}

func (MirrorRestore) recordName() string {
	return "restore-record.jsonl"
}

func (restore MirrorRestore) Run(waiting context.Context) error {
	going, stop := pairWatch{book: restore.turn.book, pair: restore.turn.pair, every: time.Second}.start(waiting)
	defer stop()
	report, err := restore.copied(going)
	if going.Err() != nil {
		return nil
	}
	return restore.finished(report, err)
}

func (restore MirrorRestore) copied(going context.Context) (passes.PassReport, error) {
	turn := restore.turn
	store := turn.buckets.StoreOf(turn.pair.Connected())
	err := MirrorMaker{}.firstProblem([]func() error{
		restore.present,
		func() error { return MirrorMaker{buckets: turn.buckets}.knownProfile(turn.pair.Profile) },
		func() error { return NewBucketClaim(store, turn.pair).CheckRestore(restore.wish.DriveId) },
	})
	if err != nil {
		return passes.PassReport{}, err
	}
	report, err := restore.pass(going, store).Run(going)
	if err != nil {
		return report, err
	}
	return report, restore.complete(report)
}

func (restore MirrorRestore) pass(going context.Context, store remote.Store) passes.RestorePass {
	progress := &restoreProgress{every: time.Second, show: func(done uint64, total uint64) {
		_ = restore.turn.save(restore.turn.status().Read().RestoringAt(done, total))
	}}
	return passes.RestorePass{
		Root: restore.wish.Drive, Files: store.Files(going), Rules: restore.turn.pair.Rules(), Present: restore.present, Progress: progress.note,
		Record: passes.NewRecordFile(restore.inFolder(restore.recordName())),
	}
}

func (restore MirrorRestore) inFolder(name string) string {
	return filepath.Join(restore.turn.book.PairFolder(restore.turn.pair.Id), name)
}

func (restore MirrorRestore) present() error {
	if !restore.mark().Present() {
		return problem.MirrorMessages{}.DriveMissing(restore.wish.Drive)
	}
	return nil
}

func (restore MirrorRestore) mark() RestoreMark {
	return NewRestoreMark(restore.wish.Drive, restore.turn.pair.Id)
}

func (MirrorRestore) complete(report passes.PassReport) error {
	if len(report.Failed) > 0 {
		return problem.MirrorMessages{}.RestoreIncomplete(len(report.Failed), report.Failed[0])
	}
	return nil
}

func (restore MirrorRestore) finished(report passes.PassReport, err error) error {
	if err != nil {
		return restore.failed(err)
	}
	return restore.switched(report)
}

func (restore MirrorRestore) failed(err error) error {
	return restore.turn.book.WhileSame(restore.turn.pair, func() error {
		restore.dropWhenDriveIsGone()
		status := restore.turn.status()
		return restore.turn.book.saved(status.Write(status.Read().In(MirrorStatus{}.Failed(), err.Error())))
	})
}

func (restore MirrorRestore) dropWhenDriveIsGone() {
	if restore.present() != nil {
		restore.wishes().DropRestore(restore.wish)
	}
}

func (restore MirrorRestore) wishes() Wishes {
	return NewWishes(restore.turn.book.PairFolder(restore.turn.pair.Id))
}

func (restore MirrorRestore) switched(report passes.PassReport) error {
	next, err := restore.takenOver()
	if err != nil {
		return restore.failed(err)
	}
	return restore.turn.book.WhileSame(next, func() error {
		restore.wishes().DropRestore(restore.wish)
		restore.mark().Remove()
		status := restore.turn.status()
		return restore.turn.book.saved(status.Write(status.Read().Finished(report, time.Now())))
	})
}

func (restore MirrorRestore) takenOver() (Pair, error) {
	next := restore.turn.pair
	next.Drive = restore.wish.Drive
	next.DriveId = restore.wish.DriveId
	next.VolumeId = nil
	return next, restore.turn.book.ChangePair(next.Id, func(saved *Pair) error {
		next.Paused = saved.Paused
		return restore.moved(saved, next)
	})
}

func (restore MirrorRestore) moved(saved *Pair, next Pair) error {
	wish, _ := restore.wishes().Restore()
	if wish != restore.wish || !saved.SameMirror(restore.turn.pair) {
		return nil
	}
	*saved = next
	store := restore.turn.buckets.StoreOf(next.Connected())
	return MirrorMaker{}.firstProblem([]func() error{
		restore.present,
		func() error { return MirrorMaker{}.marked(next) },
		func() error { return NewBucketClaim(store, next).MoveTo(next.DriveId) },
		func() error {
			return restore.turn.book.saved(os.Rename(restore.inFolder(restore.recordName()), restore.inFolder("sync-record.jsonl")))
		},
	})
}
