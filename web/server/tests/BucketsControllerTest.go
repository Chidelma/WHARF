import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type BucketsControllerTest struct {
	behaviors *BehaviorContext
}

func (test *BucketsControllerTest) useTestFiles(settingsText string) {
	folder, _ := os.MkdirTemp("", "wharf-buckets-test")
	settingsFile := filepath.Join(folder, "server.json")
	_ = os.WriteFile(settingsFile, []byte(settingsText), 0o600)
	_ = os.WriteFile(filepath.Join(folder, "credentials"), []byte("[default]\naws_access_key_id = TEST\naws_secret_access_key = TEST\n"), 0o600)
	_ = os.WriteFile(filepath.Join(folder, "config"), []byte("[default]\nendpoint_url = http://127.0.0.1:9\n"), 0o600)
	os.Setenv("HOME", folder)
	os.Setenv("AWS_SHARED_CREDENTIALS_FILE", filepath.Join(folder, "credentials"))
	os.Setenv("AWS_CONFIG_FILE", filepath.Join(folder, "config"))
	os.Setenv("WHARF_CONFIG", settingsFile)
}

func (test *BucketsControllerTest) admin() Identity {
	return Identity{Name: "admin", Roles: []string{"Admin"}}
}

func (test *BucketsControllerTest) TestTheAdminSeesTheBuckets() {
	test.useTestFiles(`{"connected_buckets":[{"id":"abc","name":"Photos","endpoint":"http://10.0.0.1","region":"r","bucket":"photos","profile":"default","path_style":true}]}`)
	views, err := (&BucketsController{}).GetBuckets(test.admin())
	Assert.IsTrue(err == nil)
	Assert.Equals("bucket-abc", views[0].Id)
}

func (test *BucketsControllerTest) TestAPersonCannotSeeTheBucketSettings() {
	test.useTestFiles(`{}`)
	_, err := (&BucketsController{}).GetSettings(Identity{Name: "ada", Roles: []string{"Person"}})
	var refused *problem.Forbidden
	Assert.IsTrue(errors.As(err, &refused))
}

func (test *BucketsControllerTest) TestTheAdminSeesTheProfiles() {
	test.useTestFiles(`{}`)
	found, err := (&BucketsController{}).GetSettings(test.admin())
	Assert.IsTrue(err == nil)
	Assert.Equals("default", found.Profiles[0])
}

func (test *BucketsControllerTest) TestAddingAndRemovingABucket() {
	test.useTestFiles(`{}`)
	view, err := (&BucketsController{}).PostBuckets(BucketForm{Name: "Far", Endpoint: "http://127.0.0.1", Bucket: "far"})
	Assert.IsTrue(err == nil)
	Assert.Equals("Far", view.Name)
	Assert.Equals("127.0.0.1", (&BucketsController{}).PostRefresh()[0].Host)
	Assert.IsTrue((&BucketsController{}).DeleteBucket(view.Id) == nil)
	Assert.IsTrue(len((&BucketsController{}).PostRefresh()) == 0)
}

func (test *BucketsControllerTest) TestRefreshingListsTheProfileProblems() {
	test.useTestFiles(`{}`)
	(&BucketsController{}).PostRefresh()
	found, _ := (&BucketsController{}).GetSettings(test.admin())
	Assert.Equals("default", found.Problems[0].Profile)
}

func (test *BucketsControllerTest) TestBucketRoutesNeedTheSettings() {
	os.Setenv("WHARF_CONFIG", "")
	_, added := (&BucketsController{}).PostBuckets(BucketForm{})
	removed := (&BucketsController{}).DeleteBucket("bucket-x")
	Assert.IsTrue(added != nil && removed != nil)
	Assert.IsTrue(len((&BucketsController{}).PostRefresh()) == 0)
}
