import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type S3BucketControllerTest struct {
	behaviors *BehaviorContext
}

func (test *S3BucketControllerTest) useTestApp() {
	folder, _ := os.MkdirTemp("", "wharf-s3-bucket-test")
	settingsFile := filepath.Join(folder, "server.json")
	_ = os.WriteFile(settingsFile, []byte(`{}`), 0o600)
	os.Setenv("HOME", folder)
	os.Setenv("WHARF_CONFIG", settingsFile)
}

func (test *S3BucketControllerTest) asked(method string, target string) *http.Request {
	test.useTestApp()
	return httptest.NewRequest(method, target, nil)
}

func (test *S3BucketControllerTest) TestAListOfABucketNeedsAKey() {
	response := (&S3BucketController{}).GetBucket("demo", test.asked(http.MethodGet, "/demo"))
	Assert.IsTrue(response.StatusCode == http.StatusForbidden)
}

func (test *S3BucketControllerTest) TestAHeadRequestForABucketNeedsAKey() {
	response := (&S3BucketController{}).HeadBucket("demo", test.asked(http.MethodHead, "/demo"))
	Assert.IsTrue(response.StatusCode == http.StatusForbidden)
}

func (test *S3BucketControllerTest) TestAFileNeedsAKey() {
	response := (&S3BucketController{}).GetObject("demo", "a.txt", test.asked(http.MethodGet, "/demo/a.txt"))
	Assert.IsTrue(response.StatusCode == http.StatusForbidden)
}

func (test *S3BucketControllerTest) TestAHeadRequestForAFileNeedsAKey() {
	response := (&S3BucketController{}).HeadObject("demo", "a.txt", test.asked(http.MethodHead, "/demo/a.txt"))
	Assert.IsTrue(response.StatusCode == http.StatusForbidden)
}
