package mirrors

import (
	"context"
	"os"
	"slices"
	"strings"

	"wharf/buckets"
	"wharf/drives"
	"wharf/problem"
	"wharf/settings"
	"wharf/volumes"
)

type MirrorBoard struct {
	book    PairBook
	catalog drives.Catalog
	buckets buckets.BucketBoard
}

func NewMirrorBoard(found settings.ServerSettings, mounts []string, board buckets.BucketBoard) MirrorBoard {
	return MirrorBoard{book: NewPairBook(found.Folder), catalog: drives.NewCatalog(found, drives.NewMountCheck(mounts)), buckets: board}
}

func OpenMirrorBoard() (MirrorBoard, error) {
	found, err := settings.FromEnvironment()
	board := buckets.NewBucketBoard(found, buckets.UsualAwsFiles(), buckets.Endpoint{}.Ports())
	return NewMirrorBoard(found, volumes.SystemVolumes().MountPaths(), board), err
}

func (board MirrorBoard) List() (MirrorList, error) {
	pairs, err := board.book.Pairs()
	views := []MirrorView{}
	for _, pair := range pairs {
		views = append(views, board.viewOf(pair))
	}
	slices.SortFunc(views, func(left MirrorView, right MirrorView) int {
		return strings.Compare(left.Id, right.Id)
	})
	return MirrorList{Mirrors: views}, err
}

func (board MirrorBoard) Add(drive string, bucket string) error {
	return MirrorMaker{book: board.book, catalog: board.catalog, buckets: board.buckets}.Add(drive, bucket)
}

func (board MirrorBoard) Remove(id string) error {
	return board.book.Change(func(pairs []Pair) ([]Pair, error) {
		index := board.book.indexOf(pairs, id)
		if index < 0 {
			return pairs, problem.MirrorMessages{}.UnknownMirror()
		}
		return slices.Delete(pairs, index, index+1), board.cleared(id)
	})
}

func (board MirrorBoard) Pause(id string, paused bool) error {
	return board.book.ChangePair(id, func(pair *Pair) error {
		pair.Paused = paused
		return board.wished(id, Wishes{}.Sync())
	})
}

func (board MirrorBoard) Ask(id string, wish string) error {
	return board.book.ChangePair(id, func(*Pair) error {
		return board.wished(id, wish)
	})
}

func (board MirrorBoard) Restore(id string, drive string) error {
	return RestoreStart{book: board.book, catalog: board.catalog}.Ask(id, drive)
}

func (board MirrorBoard) Run(waiting context.Context, id string) error {
	turn, err := board.Turn(id)
	if err != nil {
		return err
	}
	return turn.Run(waiting)
}

func (board MirrorBoard) wished(id string, wish string) error {
	return board.book.saved(NewWishes(board.book.PairFolder(id)).Ask(wish))
}

func (board MirrorBoard) cleared(id string) error {
	return board.book.saved(os.RemoveAll(board.book.PairFolder(id)))
}

func (board MirrorBoard) viewOf(pair Pair) MirrorView {
	folder := board.book.PairFolder(pair.Id)
	_, restoring := NewWishes(folder).Restore()
	status := NewStatusFile(folder).Read().Shown(pair.Paused && !restoring)
	bucketId, bucketName := board.bucketOf(pair)
	return MirrorView{
		Id: pair.Id, DriveId: board.catalog.IdOf(pair.Drive), DrivePath: pair.Drive, DriveName: board.catalog.NameOf(pair.Drive),
		BucketId: bucketId, BucketName: bucketName, BucketText: pair.RemoteText(),
		State: status.State, Detail: status.Detail, Done: status.Done, Total: status.Total, Paused: pair.Paused,
		LastSyncedSeconds: status.LastSyncedSeconds, Uploaded: status.Summary.Uploaded, Deleted: status.Summary.Deleted,
		Matched: status.Summary.Matched, Failed: status.Summary.Failed, Problems: status.Problems, Clashes: status.Clashes,
	}
}

func (board MirrorBoard) bucketOf(pair Pair) (string, string) {
	view, found := board.buckets.Matching(pair.Endpoint, pair.Bucket)
	if !found {
		return "", pair.Bucket
	}
	return view.Id, view.Name
}
