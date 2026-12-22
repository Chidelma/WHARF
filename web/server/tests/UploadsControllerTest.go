import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type UploadsControllerTest struct {
	behaviors *BehaviorContext
}

func (test *UploadsControllerTest) settingsFile() string {
	folder, _ := os.MkdirTemp("", "wharf-uploads-test")
	file := filepath.Join(folder, "server.json")
	_ = os.WriteFile(file, []byte(`{"shared_drives":[]}`), 0o600)
	return file
}

func (test *UploadsControllerTest) adminIdentity() Identity {
	return Identity{User: "admin", Roles: []string{"Admin"}}
}

func (test *UploadsControllerTest) unknownDrive() string {
	return "0123456789abcdef"
}

func (test *UploadsControllerTest) isNotShared(err error) bool {
	var missing *problem.NotFound
	return errors.As(err, &missing) && missing.Message == "this drive is not shared"
}

func (test *UploadsControllerTest) TestACheckOnAnUnknownDriveIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&UploadsController{}).PostCheck(test.adminIdentity(), test.unknownDrive(), UploadCheck{Name: "a.txt"})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
}

func (test *UploadsControllerTest) TestAFileForAnUnknownDriveIsRefused() {
	rule := "replace"
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&UploadsController{}).PutFile(test.adminIdentity(), test.unknownDrive(), "", "a.txt", 0, "", &rule, "/nowhere")
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
}

func (test *UploadsControllerTest) TestUploadsNeedTheSettings() {
	os.Setenv("WHARF_CONFIG", "")
	controller := &UploadsController{}
	_, check := controller.PostCheck(test.adminIdentity(), test.unknownDrive(), UploadCheck{})
	_, file := controller.PutFile(test.adminIdentity(), test.unknownDrive(), "", "", 0, "", nil, "")
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(check != nil && file != nil)
}

func (test *UploadsControllerTest) TestANegativeSizeIsRefused() {
	controller := &UploadsController{}
	_, check := controller.PostCheck(test.adminIdentity(), test.unknownDrive(), UploadCheck{Name: "a.txt", Size: -1})
	_, file := controller.PutFile(test.adminIdentity(), test.unknownDrive(), "", "a.txt", -1, "", nil, "")
	var refused *problem.Unopened
	Assert.IsTrue(errors.As(check, &refused) && errors.As(file, &refused))
}
