import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type SharingControllerTest struct {
	behaviors *BehaviorContext
}

func (test *SharingControllerTest) settingsFile() string {
	folder, _ := os.MkdirTemp("", "wharf-sharing-test")
	file := filepath.Join(folder, "server.json")
	_ = os.WriteFile(file, []byte(`{"shared_drives":[]}`), 0o600)
	return file
}

func (test *SharingControllerTest) personIdentity() Identity {
	return Identity{Name: "ada"}
}

func (test *SharingControllerTest) sharedDrive() string {
	return "shared-0123456789abcdef"
}

func (test *SharingControllerTest) isAdminOnly(err error) bool {
	var refused *problem.Forbidden
	return errors.As(err, &refused) && refused.Message == "only an admin can do this"
}

func (test *SharingControllerTest) TestTheSharingOfASharedItemIsNotShown() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	path := "Docs"
	_, named := (&SharingController{}).GetSharing(test.personIdentity(), test.sharedDrive(), &path)
	_, empty := (&SharingController{}).GetSharing(test.personIdentity(), test.sharedDrive(), nil)
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isAdminOnly(named))
	Assert.IsTrue(test.isAdminOnly(empty))
}

func (test *SharingControllerTest) TestASharedItemCannotBeShared() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&SharingController{}).PostSharing(test.personIdentity(), test.sharedDrive(), SharingRequest{Path: "Docs"})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isAdminOnly(err))
}

func (test *SharingControllerTest) TestSharedItemsCannotBeLookedAt() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&SharingController{}).PostSharingLook(test.personIdentity(), test.sharedDrive(), SharingLook{Paths: []string{"Docs"}})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isAdminOnly(err))
}

func (test *SharingControllerTest) TestSharedItemsCannotBeSharedTogether() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&SharingController{}).PostSharingMany(test.personIdentity(), test.sharedDrive(), SharingManyRequest{Paths: []string{"Docs"}})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isAdminOnly(err))
}

func (test *SharingControllerTest) TestEverySharingRouteNeedsTheSettings() {
	os.Setenv("WHARF_CONFIG", "")
	controller := &SharingController{}
	_, view := controller.GetSharing(test.personIdentity(), test.sharedDrive(), nil)
	_, save := controller.PostSharing(test.personIdentity(), test.sharedDrive(), SharingRequest{})
	_, look := controller.PostSharingLook(test.personIdentity(), test.sharedDrive(), SharingLook{})
	_, many := controller.PostSharingMany(test.personIdentity(), test.sharedDrive(), SharingManyRequest{})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(view != nil && save != nil && look != nil && many != nil)
}
