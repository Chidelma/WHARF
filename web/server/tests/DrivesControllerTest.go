import (
	"errors"
	"net/http"
	"net/url"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type DrivesControllerTest struct {
	behaviors *BehaviorContext
}

func (test *DrivesControllerTest) settingsFile() string {
	folder, _ := os.MkdirTemp("", "wharf-drives-test")
	file := filepath.Join(folder, "server.json")
	_ = os.WriteFile(file, []byte(`{"shared_drives":[]}`), 0o600)
	return file
}

func (test *DrivesControllerTest) TestAPersonSeesNoAdminDrives() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	views, err := (&DrivesController{}).GetDrives(Identity{User: "ada", Roles: []string{"Person"}})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(err == nil)
	Assert.Equals(0, len(views))
}

func (test *DrivesControllerTest) TestAnUnknownDriveIsNotShared() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&DrivesController{}).GetItems(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", nil)
	os.Unsetenv("WHARF_CONFIG")
	var missing *problem.NotFound
	Assert.IsTrue(errors.As(err, &missing))
	Assert.Equals("this drive is not shared", missing.Message)
}

func (test *DrivesControllerTest) TestAPathWithParentStepsIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	path := "a/../b"
	_, err := (&DrivesController{}).GetItems(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", &path)
	os.Unsetenv("WHARF_CONFIG")
	var bad *problem.BadRequest
	Assert.IsTrue(errors.As(err, &bad))
}

func (test *DrivesControllerTest) TestItemsWithoutSettingsFail() {
	_, err := (&DrivesController{}).GetItems(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", nil)
	Assert.IsTrue(err != nil)
}

func (test *DrivesControllerTest) TestTextOfAnUnknownDriveIsNotShared() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&DrivesController{}).GetText(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", nil)
	os.Unsetenv("WHARF_CONFIG")
	var missing *problem.NotFound
	Assert.IsTrue(errors.As(err, &missing))
}

func (test *DrivesControllerTest) TestTextWithoutSettingsFails() {
	_, err := (&DrivesController{}).GetText(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", nil)
	Assert.IsTrue(err != nil)
}

func (test *DrivesControllerTest) TestAPersonCannotReadADriveText() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&DrivesController{}).GetText(Identity{User: "ada", Name: "ada", Roles: []string{"Person"}}, "0123456789abcdef", nil)
	os.Unsetenv("WHARF_CONFIG")
	var refused *problem.Forbidden
	Assert.IsTrue(errors.As(err, &refused))
}

func (test *DrivesControllerTest) TestAFileOfAnUnknownDriveIsNotShared() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&DrivesController{}).GetFile(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", test.fileRequest())
	os.Unsetenv("WHARF_CONFIG")
	var missing *problem.NotFound
	Assert.IsTrue(errors.As(err, &missing))
}

func (test *DrivesControllerTest) TestAFileWithoutSettingsFails() {
	_, err := (&DrivesController{}).GetFile(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", test.fileRequest())
	Assert.IsTrue(err != nil)
}

func (test *DrivesControllerTest) fileRequest() *http.Request {
	return &http.Request{Method: "GET", Header: http.Header{}, URL: &url.URL{RawQuery: "path=a.txt"}}
}

func (test *DrivesControllerTest) TestAWatchOfAnUnknownDriveIsNotShared() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&DrivesController{}).GetWatch(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", nil)
	os.Unsetenv("WHARF_CONFIG")
	var missing *problem.NotFound
	Assert.IsTrue(errors.As(err, &missing))
}

func (test *DrivesControllerTest) TestAWatchOfABucketStaysOpen() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	answer, err := (&DrivesController{}).GetWatch(Identity{User: "admin", Roles: []string{"Admin"}}, "bucket-x", nil)
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(err == nil)
	Assert.Equals("text/event-stream", answer.Header.Get("Content-Type"))
}

func (test *DrivesControllerTest) TestAZipDownloadNeedsASharedDrive() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	request := &http.Request{URL: &url.URL{RawQuery: "path=Docs"}}
	_, err := (&DrivesController{}).GetZip(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", request)
	os.Unsetenv("WHARF_CONFIG")
	var missing *problem.NotFound
	Assert.IsTrue(errors.As(err, &missing))
	Assert.Equals("this drive is not shared", missing.Message)
}

func (test *DrivesControllerTest) TestAZipOfNothingIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	request := &http.Request{Method: "POST", URL: &url.URL{}, PostForm: url.Values{}}
	_, err := (&DrivesController{}).PostZip(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", request)
	os.Unsetenv("WHARF_CONFIG")
	var bad *problem.BadRequest
	Assert.IsTrue(errors.As(err, &bad))
}

func (test *DrivesControllerTest) TestZipDownloadsWithoutSettingsFail() {
	os.Setenv("WHARF_CONFIG", "/nowhere/server.json")
	request := &http.Request{URL: &url.URL{}, PostForm: url.Values{}}
	_, one := (&DrivesController{}).GetZip(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", request)
	_, many := (&DrivesController{}).PostZip(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", request)
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(one != nil && many != nil)
}

func (test *DrivesControllerTest) TestASearchWithABadNumberIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	request := &http.Request{URL: &url.URL{RawQuery: "query=plan&after=-1"}}
	_, err := (&DrivesController{}).GetSearch(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", request)
	os.Unsetenv("WHARF_CONFIG")
	var bad *problem.BadRequest
	Assert.IsTrue(errors.As(err, &bad))
}

func (test *DrivesControllerTest) TestASearchOfAnUnknownDriveIsNotShared() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&DrivesController{}).GetSearch(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", test.fileRequest())
	os.Unsetenv("WHARF_CONFIG")
	var missing *problem.NotFound
	Assert.IsTrue(errors.As(err, &missing))
}

func (test *DrivesControllerTest) TestASearchWithoutSettingsFails() {
	_, err := (&DrivesController{}).GetSearch(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef", test.fileRequest())
	Assert.IsTrue(err != nil)
}
