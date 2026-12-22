package mirrors

import (
	"slices"
	"strings"

	"wharf/buckets"
	"wharf/problem"
	"wharf/remote"
)

type BucketClaim struct {
	store   remote.Store
	bucket  string
	driveId string
}

func NewBucketClaim(store remote.Store, pair Pair) BucketClaim {
	return BucketClaim{store: store, bucket: pair.Bucket, driveId: pair.DriveId}
}

func (BucketClaim) key() string {
	return DriveMarker{}.FileName()
}

func (claim BucketClaim) Take() error {
	owner, claimed, err := claim.store.Texts().Read(claim.key())
	if err != nil {
		return claim.refused(err)
	}
	err = claim.free(owner, claimed)
	if err != nil {
		return err
	}
	return claim.refused(claim.store.Texts().Write(claim.key(), claim.driveId+"\n"))
}

func (claim BucketClaim) Check() error {
	owner, _, err := claim.store.Texts().Read(claim.key())
	if err != nil {
		return claim.refused(err)
	}
	return claim.owned(owner)
}

func (claim BucketClaim) CheckRestore(next string) error {
	owner, _, err := claim.store.Texts().Read(claim.key())
	if err != nil {
		return claim.refused(err)
	}
	if slices.Contains([]string{"", next}, strings.TrimSpace(owner)) {
		return nil
	}
	return claim.owned(owner)
}

func (claim BucketClaim) MoveTo(next string) error {
	return claim.refused(claim.store.Texts().Write(claim.key(), next+"\n"))
}

func (claim BucketClaim) free(owner string, claimed bool) error {
	if claimed {
		return claim.owned(owner)
	}
	return claim.unclaimed()
}

func (claim BucketClaim) unclaimed() error {
	empty, err := claim.store.Objects().Empty()
	if err != nil {
		return claim.refused(err)
	}
	return claim.unused(empty)
}

func (claim BucketClaim) owned(owner string) error {
	if strings.TrimSpace(owner) != claim.driveId {
		return problem.MirrorMessages{}.BucketClaimed(claim.bucket)
	}
	return nil
}

func (claim BucketClaim) unused(empty bool) error {
	if !empty {
		return problem.MirrorMessages{}.BucketNotEmpty(claim.bucket)
	}
	return nil
}

func (BucketClaim) refused(err error) error {
	if err != nil {
		return problem.Messages{}.StorageRefused(buckets.RemoteSentence{}.Of(err))
	}
	return nil
}
