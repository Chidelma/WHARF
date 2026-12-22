package buckets_test

import (
	"testing"

	"wharf/buckets"
	"wharf/testkit"
)

func TestAccountBucketsUseTheProfileRegionAndEndpoint(t *testing.T) {
	files := awsFolder(t, "", "[profile lab]\nregion = eu-west-1\n[profile custom]\nendpoint_url = http://10.0.0.5:9000/\n")
	account := buckets.NewAccountBuckets(files, t.TempDir())
	testkit.NewCheck(t).Equal("eu-west-1", account.RegionOf("lab"))
	testkit.NewCheck(t).Equal("us-east-1", account.RegionOf("custom"))
	testkit.NewCheck(t).Equal("https://s3.eu-west-1.amazonaws.com", account.EndpointOf("lab", "eu-west-1"))
	testkit.NewCheck(t).Equal("http://10.0.0.5:9000", account.EndpointOf("custom", "us-east-1"))
	testkit.NewCheck(t).True(len(account.Listing().Buckets) == 0)
}
