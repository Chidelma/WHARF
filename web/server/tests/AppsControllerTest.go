import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type AppsControllerTest struct {
	behaviors *BehaviorContext
}

func (test *AppsControllerTest) useTestApp() {
	folder, _ := os.MkdirTemp("", "wharf-apps-test")
	settingsFile := filepath.Join(folder, "server.json")
	_ = os.WriteFile(settingsFile, []byte(`{}`), 0o600)
	_ = os.WriteFile(filepath.Join(folder, "apps.json"), []byte(`{"apps":[{"name":"photos","drive":"/nowhere","access_key":"one","secret_key":"two"}]}`), 0o600)
	os.Setenv("HOME", folder)
	os.Setenv("WHARF_CONFIG", settingsFile)
}

func (test *AppsControllerTest) isMissing(err error) bool {
	var missing *problem.NotFound
	return errors.As(err, &missing)
}

func (test *AppsControllerTest) TestTheReportListsTheApps() {
	test.useTestApp()
	report, err := (&AppsController{}).GetApps()
	Assert.IsTrue(err == nil)
	Assert.Equals("one", report.Apps[0].AccessKey)
}

func (test *AppsControllerTest) TestAnAppNeedsASharedDrive() {
	test.useTestApp()
	_, err := (&AppsController{}).PostApps(AppRequest{Name: "music", Drive: "0123456789abcdef"})
	Assert.IsTrue(test.isMissing(err))
}

func (test *AppsControllerTest) TestAKeyIsRenewed() {
	test.useTestApp()
	renewed, err := (&AppsController{}).PostKey("photos")
	Assert.IsTrue(err == nil)
	Assert.IsTrue(renewed.SecretKey != "two")
}

func (test *AppsControllerTest) TestALimitedKeyIsMadeAndRemoved() {
	test.useTestApp()
	key, err := (&AppsController{}).PostKeys("photos", KeyRequest{Name: "backup", Prefix: "one/", ReadOnly: true})
	Assert.IsTrue(err == nil)
	Assert.Equals("backup", key.KeyName)
	report, err := (&AppsController{}).DeleteKey("photos", "backup")
	Assert.IsTrue(err == nil)
	Assert.IsTrue(len(report.Apps[0].Keys) == 0)
}

func (test *AppsControllerTest) TestTheLimitsAreSaved() {
	test.useTestApp()
	bytes := int64(10)
	report, err := (&AppsController{}).PostLimits("photos", AppLimits{FileBytes: &bytes})
	Assert.IsTrue(err == nil)
	Assert.IsTrue(*report.Apps[0].FileBytes == 10)
}

func (test *AppsControllerTest) TestTheAddressesAreSaved() {
	test.useTestApp()
	report, err := (&AppsController{}).PostAllow("photos", AppAllow{Allow: []string{"10.0.0.0/8"}})
	Assert.IsTrue(err == nil)
	Assert.Equals("10.0.0.0/8", report.Apps[0].Allow[0])
}

func (test *AppsControllerTest) TestARemovedAppIsGone() {
	test.useTestApp()
	report, err := (&AppsController{}).DeleteApp("photos")
	Assert.IsTrue(err == nil)
	Assert.IsTrue(len(report.Apps) == 0)
}

func (test *AppsControllerTest) TestAnUnknownAppIsNotFound() {
	test.useTestApp()
	_, err := (&AppsController{}).DeleteApp("music")
	Assert.IsTrue(test.isMissing(err))
}
