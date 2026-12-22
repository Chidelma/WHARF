import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type DriveSharingControllerTest struct {
	behaviors *BehaviorContext
}

func (test *DriveSharingControllerTest) settingsFile() string {
	folder, _ := os.MkdirTemp("", "wharf-drive-sharing-test")
	file := filepath.Join(folder, "server.json")
	_ = os.WriteFile(file, []byte(`{"shared_drives":[]}`), 0o600)
	return file
}

func (test *DriveSharingControllerTest) personIdentity() Identity {
	return Identity{Name: "ada"}
}

func (test *DriveSharingControllerTest) isAdminOnly(err error) bool {
	var refused *problem.Forbidden
	return errors.As(err, &refused) && refused.Message == "only an admin can do this"
}

func (test *DriveSharingControllerTest) TestAPersonCannotShareADrive() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	err := (&DriveSharingController{}).PostShare(test.personIdentity(), "0123456789abcdef", ShareRequest{Access: "read-only"})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isAdminOnly(err))
}

func (test *DriveSharingControllerTest) TestAPersonCannotStopSharingADrive() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	err := (&DriveSharingController{}).DeleteShare(test.personIdentity(), "0123456789abcdef")
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isAdminOnly(err))
}

func (test *DriveSharingControllerTest) TestDriveSharingNeedsTheSettings() {
	os.Setenv("WHARF_CONFIG", "")
	share := (&DriveSharingController{}).PostShare(test.personIdentity(), "0123456789abcdef", ShareRequest{})
	stop := (&DriveSharingController{}).DeleteShare(test.personIdentity(), "0123456789abcdef")
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(share != nil && stop != nil)
}
