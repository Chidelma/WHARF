package mirrors

import (
	"os"
	"path/filepath"
	"slices"
	"strconv"

	"wharf/buckets"
	"wharf/drives"
	"wharf/problem"
	"wharf/remote"
)

type MirrorMaker struct {
	book    PairBook
	catalog drives.Catalog
	buckets buckets.BucketBoard
}

func (MirrorMaker) idStart() string {
	return "pair-"
}

func (maker MirrorMaker) Add(drive string, bucket string) error {
	wanted, err := maker.wanted(drive, bucket)
	if err != nil {
		return err
	}
	store := maker.buckets.StoreOf(wanted.Connected())
	found, err := store.BucketState()
	if err != nil {
		return BucketClaim{}.refused(err)
	}
	return maker.book.Change(func(pairs []Pair) ([]Pair, error) {
		wanted.Id = maker.nextId(pairs)
		return append(pairs, wanted), maker.firstProblem([]func() error{
			func() error { return maker.driveFree(pairs, wanted.Drive) },
			func() error { return maker.bucketFree(pairs, wanted) },
			func() error { return maker.marked(wanted) },
			func() error { return maker.created(store, found) },
			func() error { return NewBucketClaim(store, wanted).Take() },
		})
	})
}

func (maker MirrorMaker) wanted(drive string, place string) (Pair, error) {
	shared, err := maker.catalog.SharedDrive(drive)
	if err != nil {
		return Pair{}, err
	}
	bucket, err := maker.buckets.Bucket(place)
	if err != nil {
		return Pair{}, err
	}
	real, err := maker.realFolder(shared.Path)
	if err != nil {
		return Pair{}, err
	}
	pair := Pair{}.Of(filepath.Base(shared.Path), real, bucket)
	pair.DriveId = NewDriveMarker(real).IdOrNew()
	return pair, maker.knownProfile(bucket.Profile)
}

func (MirrorMaker) realFolder(path string) (string, error) {
	real, err := filepath.EvalSymlinks(path)
	if err != nil {
		return "", problem.MirrorMessages{}.DriveMissing(path)
	}
	about, err := os.Stat(real)
	if err != nil || !about.IsDir() {
		return "", problem.MirrorMessages{}.DriveMissing(real)
	}
	return real, nil
}

func (maker MirrorMaker) knownProfile(profile string) error {
	if !maker.buckets.HasProfile(profile) {
		return problem.MirrorMessages{}.MissingProfile(profile)
	}
	return nil
}

func (MirrorMaker) firstProblem(checks []func() error) error {
	for _, check := range checks {
		if err := check(); err != nil {
			return err
		}
	}
	return nil
}

func (maker MirrorMaker) driveFree(pairs []Pair, drive string) error {
	if maker.overlaps(pairs, drive) {
		return problem.MirrorMessages{}.DriveInUse(drive)
	}
	return nil
}

func (maker MirrorMaker) overlaps(pairs []Pair, drive string) bool {
	settings := Pair{Drive: maker.realOrSame(maker.book.Folder())}
	return slices.ContainsFunc(append([]Pair{settings}, pairs...), func(pair Pair) bool {
		return pair.Overlaps(drive)
	})
}

func (MirrorMaker) realOrSame(path string) string {
	real, err := filepath.EvalSymlinks(path)
	if err != nil {
		return path
	}
	return real
}

func (MirrorMaker) bucketFree(pairs []Pair, wanted Pair) error {
	if slices.ContainsFunc(pairs, wanted.SameBucket) {
		return problem.MirrorMessages{}.BucketInUse(wanted.Bucket)
	}
	return nil
}

func (MirrorMaker) marked(pair Pair) error {
	if NewDriveMarker(pair.Drive).Write(pair.DriveId) != nil {
		return problem.MirrorMessages{}.ReadOnlyDrive(pair.Drive)
	}
	return nil
}

func (maker MirrorMaker) created(store remote.Store, found bool) error {
	if found {
		return nil
	}
	return BucketClaim{}.refused(store.CreateBucket())
}

func (maker MirrorMaker) nextId(pairs []Pair) string {
	number := 1
	for maker.book.indexOf(pairs, maker.idAt(number)) >= 0 {
		number++
	}
	return maker.idAt(number)
}

func (maker MirrorMaker) idAt(number int) string {
	return maker.idStart() + strconv.Itoa(number)
}
