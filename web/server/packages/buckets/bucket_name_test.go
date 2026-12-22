package buckets_test

import (
	"testing"

	"wharf/buckets"
	"wharf/testkit"
)

func TestGoodBucketNamesPass(t *testing.T) {
	testkit.NewCheck(t).NoError(buckets.BucketName{}.Check("photos-2026.backup"))
}

func TestBadBucketNamesAreRefused(t *testing.T) {
	testkit.NewCheck(t).True(buckets.BucketName{}.Check("ab") != nil)
	testkit.NewCheck(t).True(buckets.BucketName{}.Check("Photos") != nil)
	testkit.NewCheck(t).True(buckets.BucketName{}.Check("-photos") != nil)
	testkit.NewCheck(t).True(buckets.BucketName{}.Check("photos-") != nil)
	testkit.NewCheck(t).Equal(`"ab" cannot be a bucket name: use 3 to 63 lower-case letters, digits, dots or hyphens, starting and ending with a letter or digit`, buckets.BucketName{}.Check("ab").Error())
}
