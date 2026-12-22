package buckets

import (
	"crypto/rand"
	"encoding/hex"
	"errors"
	"fmt"
	"os"
	"slices"
	"strings"
	"unicode/utf8"

	"wharf/drives"
	"wharf/problem"
	"wharf/remote"
	"wharf/settings"
)

type BucketBoard struct {
	found   settings.ServerSettings
	aws     AwsFiles
	account AccountBuckets
	ports   []int
}

func NewBucketBoard(found settings.ServerSettings, aws AwsFiles, ports []int) BucketBoard {
	return BucketBoard{found: found, aws: aws, account: NewAccountBuckets(aws, found.Folder), ports: ports}
}

func OpenBucketBoard() (BucketBoard, error) {
	found, err := settings.FromEnvironment()
	return NewBucketBoard(found, UsualAwsFiles(), Endpoint{}.Ports()), err
}

func (BucketBoard) placePrefix() string {
	return "bucket-"
}

func (BucketBoard) longestName() int {
	return 64
}

func (BucketBoard) mostHosts() int {
	return 64
}

func (BucketBoard) idBytes() int {
	return 6
}

func (board BucketBoard) Views() []BucketView {
	views := board.viewsOf(board.found.Buckets, false)
	return append(views, board.newAccountViews(views)...)
}

func (board BucketBoard) Settings(admin bool) BucketSettings {
	return BucketSettings{Local: admin, Profiles: board.aws.ProfileNames(), CredentialsFile: board.aws.Credentials, Problems: board.account.Listing().Problems}
}

func (board BucketBoard) Refresh() []HostEntry {
	board.reported(board.refreshed())
	return board.Hosts()
}

func (board BucketBoard) refreshed() error {
	if board.found.File == "" {
		return errors.New("there is no settings file")
	}
	return board.account.Refresh()
}

func (BucketBoard) reported(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, "wharf: the account buckets cannot be saved: "+err.Error())
	}
}

func (board BucketBoard) Add(form BucketForm) (BucketView, error) {
	bucket, err := board.bucketOf(form)
	if err != nil {
		return BucketView{}, err
	}
	buckets := append(slices.Clone(board.found.Buckets), bucket)
	err = board.withinHostLimit(buckets)
	if err != nil {
		return BucketView{}, err
	}
	err = board.checkedNow(bucket)
	if err != nil {
		return BucketView{}, err
	}
	return board.viewsOf([]settings.ConnectedBucket{bucket}, false)[0], settings.NewSettingsFile(board.found.File).SaveBuckets(buckets)
}

func (board BucketBoard) Remove(place string) error {
	bucket, connected, err := board.find(place)
	if err != nil {
		return err
	}
	err = board.unmirrored(bucket)
	if err != nil {
		return err
	}
	err = board.removable(bucket, connected)
	if err != nil {
		return err
	}
	return settings.NewSettingsFile(board.found.File).SaveBuckets(board.without(bucket.Id))
}

func (board BucketBoard) Hosts() []HostEntry {
	return board.hostsOf(board.found.Buckets)
}

func (board BucketBoard) viewsOf(buckets []settings.ConnectedBucket, automatic bool) []BucketView {
	views := []BucketView{}
	for _, bucket := range buckets {
		views = append(views, BucketView{Id: board.placePrefix() + bucket.Id, Name: bucket.Name, Bucket: bucket.Bucket, Endpoint: bucket.Endpoint, Profile: bucket.Profile, Automatic: automatic})
	}
	return views
}

func (board BucketBoard) newAccountViews(connected []BucketView) []BucketView {
	fresh := slices.DeleteFunc(board.account.Listing().Buckets, func(bucket settings.ConnectedBucket) bool {
		return board.alreadyConnected(connected, bucket)
	})
	return board.viewsOf(fresh, true)
}

func (BucketBoard) alreadyConnected(connected []BucketView, bucket settings.ConnectedBucket) bool {
	return slices.ContainsFunc(connected, func(view BucketView) bool {
		return Endpoint{view.Endpoint}.Plain() == Endpoint{bucket.Endpoint}.Plain() && view.Bucket == bucket.Bucket
	})
}

func (board BucketBoard) bucketOf(form BucketForm) (settings.ConnectedBucket, error) {
	profile := board.aws.firstOf(strings.TrimSpace(form.Profile), board.aws.defaultProfile())
	bucket := settings.ConnectedBucket{
		Id:        board.newId(),
		Name:      strings.TrimSpace(form.Name),
		Endpoint:  strings.TrimRight(strings.TrimSpace(form.Endpoint), "/"),
		Region:    board.aws.firstOf(strings.TrimSpace(form.Region), board.account.defaultRegion()),
		Bucket:    form.Bucket,
		Profile:   profile,
		PathStyle: true,
	}
	return bucket, board.firstProblem([]func() error{
		func() error { return board.knownProfile(profile) },
		func() error { return board.goodName(bucket.Name) },
		func() error { return board.goodEndpoint(Endpoint{bucket.Endpoint}) },
		func() error { return BucketName{}.Check(bucket.Bucket) },
		func() error { return board.goodPort(Endpoint{bucket.Endpoint}) },
		func() error { return board.notLocalhost(Endpoint{bucket.Endpoint}) },
	})
}

func (BucketBoard) firstProblem(checks []func() error) error {
	for _, check := range checks {
		if err := check(); err != nil {
			return err
		}
	}
	return nil
}

func (board BucketBoard) knownProfile(profile string) error {
	if !board.aws.HasProfile(profile) {
		return problem.Messages{}.NoProfile(profile, board.aws.Credentials)
	}
	return nil
}

func (board BucketBoard) goodName(name string) error {
	length := utf8.RuneCountInString(name)
	if length < 1 || length > board.longestName() {
		return problem.Messages{}.BadBucketLabel()
	}
	return nil
}

func (BucketBoard) goodEndpoint(endpoint Endpoint) error {
	if !endpoint.IsWeb() {
		return problem.Messages{}.BadEndpoint()
	}
	return nil
}

func (board BucketBoard) goodPort(endpoint Endpoint) error {
	if !endpoint.IsAmazon() && !endpoint.HasAllowedPort(board.ports) {
		return problem.Messages{}.BadEndpointPort(endpoint.PortsText(board.ports))
	}
	return nil
}

func (BucketBoard) notLocalhost(endpoint Endpoint) error {
	if endpoint.IsLocalhostName() {
		return problem.Messages{}.LocalhostName()
	}
	return nil
}

func (board BucketBoard) newId() string {
	random := make([]byte, board.idBytes())
	_, _ = rand.Read(random)
	return hex.EncodeToString(random)
}

func (board BucketBoard) withinHostLimit(buckets []settings.ConnectedBucket) error {
	if len(board.hostsOf(buckets)) > board.mostHosts() {
		return problem.Messages{}.TooManyHosts()
	}
	return nil
}

func (board BucketBoard) hostsOf(buckets []settings.ConnectedBucket) []HostEntry {
	endpoints := []Endpoint{}
	for _, bucket := range buckets {
		endpoints = append(endpoints, Endpoint{bucket.Endpoint})
	}
	return board.uniqueHosts(append(endpoints, board.profileEndpoints()...))
}

func (board BucketBoard) profileEndpoints() []Endpoint {
	endpoints := []Endpoint{}
	for _, profile := range board.aws.ProfileNames() {
		endpoints = append(endpoints, Endpoint{board.aws.Setting(profile, "endpoint_url")})
	}
	return endpoints
}

func (board BucketBoard) uniqueHosts(endpoints []Endpoint) []HostEntry {
	kept := map[HostEntry]bool{}
	for _, endpoint := range endpoints {
		board.keep(kept, endpoint)
	}
	return board.sortedHosts(kept)
}

func (board BucketBoard) keep(kept map[HostEntry]bool, endpoint Endpoint) {
	if endpoint.IsWeb() && !endpoint.IsAmazon() && !endpoint.IsLocalhostName() && endpoint.HasAllowedPort(board.ports) {
		kept[endpoint.Host()] = true
	}
}

func (board BucketBoard) sortedHosts(kept map[HostEntry]bool) []HostEntry {
	hosts := []HostEntry{}
	for host := range kept {
		hosts = append(hosts, host)
	}
	slices.SortFunc(hosts, func(left HostEntry, right HostEntry) int {
		return strings.Compare(board.sortKey(left), board.sortKey(right))
	})
	return hosts
}

func (BucketBoard) sortKey(host HostEntry) string {
	return fmt.Sprintf("%s:%05d", host.Host, host.Port)
}

func (board BucketBoard) checkedNow(bucket settings.ConnectedBucket) error {
	store := board.StoreOf(bucket)
	found, err := store.BucketState()
	err = board.createdWhenMissing(store, found, err)
	return board.refused(board.forgiven(Endpoint{bucket.Endpoint}, err))
}

func (board BucketBoard) StoreOf(bucket settings.ConnectedBucket) remote.Store {
	return remote.NewStore(remote.Place{Endpoint: bucket.Endpoint, Region: bucket.Region, Bucket: bucket.Bucket}, board.aws.KeyOf(bucket.Profile))
}

func (BucketBoard) createdWhenMissing(store remote.Store, found bool, err error) error {
	if err != nil || found {
		return err
	}
	return store.CreateBucket()
}

func (BucketBoard) forgiven(endpoint Endpoint, err error) error {
	refusal := &remote.RemoteError{}
	if errors.As(err, &refusal) && refusal.Unreachable && !endpoint.IsAmazon() {
		return nil
	}
	return err
}

func (BucketBoard) refused(err error) error {
	if err != nil {
		return problem.Messages{}.StorageRefused(RemoteSentence{}.Of(err))
	}
	return nil
}

func (board BucketBoard) Bucket(place string) (settings.ConnectedBucket, error) {
	bucket, _, err := board.find(place)
	return bucket, err
}

func (board BucketBoard) HasProfile(profile string) bool {
	return board.aws.HasProfile(profile)
}

func (board BucketBoard) Matching(endpoint string, bucket string) (BucketView, bool) {
	views := board.Views()
	index := slices.IndexFunc(views, func(view BucketView) bool {
		return Endpoint{view.Endpoint}.Plain() == Endpoint{endpoint}.Plain() && view.Bucket == bucket
	})
	if index < 0 {
		return BucketView{}, false
	}
	return views[index], true
}

func (board BucketBoard) find(place string) (settings.ConnectedBucket, bool, error) {
	id, _ := strings.CutPrefix(place, board.placePrefix())
	index := slices.IndexFunc(board.found.Buckets, func(bucket settings.ConnectedBucket) bool {
		return bucket.Id == id
	})
	if index >= 0 {
		return board.found.Buckets[index], true, nil
	}
	return board.findAccount(id)
}

func (board BucketBoard) findAccount(id string) (settings.ConnectedBucket, bool, error) {
	listed := board.account.Listing().Buckets
	index := slices.IndexFunc(listed, func(bucket settings.ConnectedBucket) bool {
		return bucket.Id == id
	})
	if index < 0 {
		return settings.ConnectedBucket{}, false, problem.Messages{}.NotShared()
	}
	return listed[index], false, nil
}

func (board BucketBoard) unmirrored(bucket settings.ConnectedBucket) error {
	if drives.LoadMirrorPairs(board.found.Folder).UseBucket(bucket.Endpoint, bucket.Bucket) {
		return problem.Messages{}.MirrorUsesBucket()
	}
	return nil
}

func (BucketBoard) removable(bucket settings.ConnectedBucket, connected bool) error {
	if !connected {
		return problem.Messages{}.FromProfile(bucket.Name, bucket.Profile)
	}
	return nil
}

func (board BucketBoard) without(id string) []settings.ConnectedBucket {
	return slices.DeleteFunc(slices.Clone(board.found.Buckets), func(bucket settings.ConnectedBucket) bool {
		return bucket.Id == id
	})
}
