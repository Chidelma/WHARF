package buckets

import (
	"encoding/hex"
	"path/filepath"
	"strings"

	"wharf/accounts"
	"wharf/remote"
	"wharf/settings"
)

type AccountBuckets struct {
	aws  AwsFiles
	file accounts.PrivateFile
}

func NewAccountBuckets(aws AwsFiles, folder string) AccountBuckets {
	return AccountBuckets{aws: aws, file: accounts.NewPrivateFile(filepath.Join(folder, "server-buckets", "account.json"))}
}

func (AccountBuckets) defaultRegion() string {
	return "us-east-1"
}

func (account AccountBuckets) Listing() AccountListing {
	listing := AccountListing{Buckets: []settings.ConnectedBucket{}, Problems: []ProfileProblem{}}
	_ = account.file.Read(&listing)
	return listing
}

func (account AccountBuckets) Refresh() error {
	return account.file.Write(account.listingOf(account.aws.ProfileNames()))
}

func (account AccountBuckets) listingOf(profiles []string) AccountListing {
	listing := AccountListing{Buckets: []settings.ConnectedBucket{}, Problems: []ProfileProblem{}}
	for _, profile := range profiles {
		listing = account.added(listing, profile)
	}
	return listing
}

func (account AccountBuckets) added(listing AccountListing, profile string) AccountListing {
	region := account.RegionOf(profile)
	store := remote.NewStore(remote.Place{Endpoint: account.EndpointOf(profile, region), Region: region}, account.aws.KeyOf(profile))
	found, err := store.AccountBuckets()
	if err != nil {
		listing.Problems = append(listing.Problems, ProfileProblem{Profile: profile, Message: RemoteSentence{}.Of(err)})
		return listing
	}
	listing.Buckets = append(listing.Buckets, account.connectedAll(profile, region, found)...)
	return listing
}

func (account AccountBuckets) connectedAll(profile string, region string, found []remote.AccountBucket) []settings.ConnectedBucket {
	buckets := []settings.ConnectedBucket{}
	for _, bucket := range found {
		buckets = append(buckets, account.connectedOf(profile, account.aws.firstOf(bucket.Region, region), bucket.Name))
	}
	return buckets
}

func (account AccountBuckets) connectedOf(profile string, region string, name string) settings.ConnectedBucket {
	return settings.ConnectedBucket{
		Id:        "aws-" + hex.EncodeToString([]byte(profile)) + "-" + name,
		Name:      name,
		Endpoint:  account.EndpointOf(profile, region),
		Region:    region,
		Bucket:    name,
		Profile:   profile,
		PathStyle: true,
	}
}

func (account AccountBuckets) RegionOf(profile string) string {
	return account.aws.firstOf(account.aws.Setting(profile, "region"), account.defaultRegion())
}

func (account AccountBuckets) EndpointOf(profile string, region string) string {
	custom := strings.TrimRight(account.aws.Setting(profile, "endpoint_url"), "/")
	return account.aws.firstOf(custom, "https://s3."+region+".amazonaws.com")
}
