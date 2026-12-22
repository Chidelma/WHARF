import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type S3RootControllerTest struct {
	behaviors *BehaviorContext
}

func (test *S3RootControllerTest) useTestApp() {
	folder, _ := os.MkdirTemp("", "wharf-s3-root-test")
	settingsFile := filepath.Join(folder, "server.json")
	_ = os.WriteFile(settingsFile, []byte(`{}`), 0o600)
	os.Setenv("HOME", folder)
	os.Setenv("WHARF_CONFIG", settingsFile)
}

func (test *S3RootControllerTest) TestAListOfBucketsNeedsAKey() {
	test.useTestApp()
	response := (&S3RootController{}).GetBuckets(httptest.NewRequest(http.MethodGet, "/", nil))
	Assert.IsTrue(response.StatusCode == http.StatusForbidden)
}

func (test *S3RootControllerTest) TestAHeadRequestForTheBucketsNeedsAKey() {
	test.useTestApp()
	response := (&S3RootController{}).HeadBuckets(httptest.NewRequest(http.MethodHead, "/", nil))
	Assert.IsTrue(response.StatusCode == http.StatusForbidden)
}
