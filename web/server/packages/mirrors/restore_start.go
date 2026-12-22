package mirrors

import (
	"slices"

	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
)

type RestoreStart struct {
	book    PairBook
	catalog drives.Catalog
}

func (start RestoreStart) Ask(id string, driveId string) error {
	drive, err := start.writable(driveId)
	if err != nil {
		return err
	}
	return start.book.Change(func(pairs []Pair) ([]Pair, error) {
		index := start.book.indexOf(pairs, id)
		if index < 0 {
			return pairs, problem.MirrorMessages{}.UnknownMirror()
		}
		return pairs, start.asked(slices.Delete(slices.Clone(pairs), index, index+1), id, drive)
	})
}

func (start RestoreStart) writable(driveId string) (string, error) {
	shared, err := start.catalog.SharedDrive(driveId)
	if err != nil {
		return "", err
	}
	return start.realFolder(shared)
}

func (start RestoreStart) realFolder(shared settings.SharedDrive) (string, error) {
	if !shared.Writable() {
		return "", problem.Messages{}.ReadOnly()
	}
	return MirrorMaker{}.realFolder(shared.Path)
}

func (start RestoreStart) asked(others []Pair, id string, drive string) error {
	folder := start.book.PairFolder(id)
	status := NewStatusFile(folder)
	wish := RestoreWish{Drive: drive, DriveId: start.nextId(folder, drive)}
	return MirrorMaker{}.firstProblem([]func() error{
		func() error { return MirrorMaker{book: start.book}.driveFree(others, drive) },
		func() error { return NewEmptyDrive(drive, id).Check() },
		func() error { return start.marked(drive, id) },
		func() error { return start.book.saved(NewWishes(folder).AskRestore(wish)) },
		func() error { return start.book.saved(status.Write(status.Read().RestoringAt(0, 0))) },
	})
}

func (RestoreStart) nextId(folder string, drive string) string {
	earlier, waiting := NewWishes(folder).Restore()
	if waiting {
		return earlier.DriveId
	}
	return NewDriveMarker(drive).newId()
}

func (RestoreStart) marked(drive string, id string) error {
	if NewRestoreMark(drive, id).Write() != nil {
		return problem.MirrorMessages{}.ReadOnlyDrive(drive)
	}
	return nil
}
