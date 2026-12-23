import (
	"wharf/buckets"
	"wharf/places"
	"wharf/problem"
)

// @RequestRoute("/api/buckets")
type BucketsController struct{}

// @GetRoute
// @Allow(Person, Admin)
func (controller *BucketsController) GetBuckets(
	// @FromIdentity
	identity Identity) ([]BucketView, error) {
	board, err := controller.adminBoard(identity)
	return controller.viewsOf(board.Views()), err
}

// @GetRoute("/settings")
// @Allow(Person, Admin)
func (controller *BucketsController) GetSettings(
	// @FromIdentity
	identity Identity) (BucketSettings, error) {
	board, err := controller.adminBoard(identity)
	return BucketSettings{board.Settings(true)}, err
}

// @PostRoute
// @Allow(Admin)
func (controller *BucketsController) PostBuckets(
	// @FromBody
	form BucketForm) (BucketView, error) {
	board, err := buckets.OpenBucketBoard()
	if err != nil {
		return BucketView{}, err
	}
	view, err := board.Add(buckets.BucketForm(form))
	return BucketView{view}, err
}

// @DeleteRoute("/{id}")
// @Allow(Admin)
func (controller *BucketsController) DeleteBucket(
	// @FromPath
	id string) error {
	board, err := buckets.OpenBucketBoard()
	if err != nil {
		return err
	}
	return board.Remove(id)
}

// @PostRoute("/refresh")
// @Allow(Admin)
// @ChangesOutgoingHosts("buckets")
func (controller *BucketsController) PostRefresh() []OutgoingHost {
	board, _ := buckets.OpenBucketBoard()
	return controller.hostsOf(board.Refresh())
}

func (controller *BucketsController) adminBoard(identity Identity) (buckets.BucketBoard, error) {
	board, err := buckets.OpenBucketBoard()
	if err == nil && !(places.Visitor{Roles: identity.Roles}).IsAdmin() {
		err = problem.Messages{}.AdminOnly()
	}
	return board, err
}

func (controller *BucketsController) viewsOf(found []buckets.BucketView) []BucketView {
	views := []BucketView{}
	for _, view := range found {
		views = append(views, BucketView{view})
	}
	return views
}

func (controller *BucketsController) hostsOf(found []buckets.HostEntry) []OutgoingHost {
	hosts := []OutgoingHost{}
	for _, host := range found {
		hosts = append(hosts, OutgoingHost(host))
	}
	return hosts
}
