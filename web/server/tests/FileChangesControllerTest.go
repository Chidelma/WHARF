import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type FileChangesControllerTest struct {
	behaviors *BehaviorContext
}

func (test *FileChangesControllerTest) settingsFile() string {
	folder, _ := os.MkdirTemp("", "wharf-changes-test")
	file := filepath.Join(folder, "server.json")
	_ = os.WriteFile(file, []byte(`{"shared_drives":[]}`), 0o600)
	return file
}

func (test *FileChangesControllerTest) adminIdentity() Identity {
	return Identity{User: "admin", Roles: []string{"Admin"}}
}

func (test *FileChangesControllerTest) unknownDrive() string {
	return "0123456789abcdef"
}

func (test *FileChangesControllerTest) isNotShared(err error) bool {
	var missing *problem.NotFound
	return errors.As(err, &missing) && missing.Message == "this drive is not shared"
}

func (test *FileChangesControllerTest) TestANewFolderOnAnUnknownDriveIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&FileChangesController{}).PostFolders(test.adminIdentity(), test.unknownDrive(), NameRequest{Name: "New"})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
}

func (test *FileChangesControllerTest) TestARenameOnAnUnknownDriveIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&FileChangesController{}).PostRename(test.adminIdentity(), test.unknownDrive(), NameRequest{Path: "a", Name: "b"})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
}

func (test *FileChangesControllerTest) TestTrashOnAnUnknownDriveIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&FileChangesController{}).PostTrash(test.adminIdentity(), test.unknownDrive(), PathsRequest{Paths: []string{"a"}})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
}

func (test *FileChangesControllerTest) TestTheTrashListOfAnUnknownDriveIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	records, err := (&FileChangesController{}).GetTrash(test.adminIdentity(), test.unknownDrive())
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
	Assert.Equals(0, len(records))
}

func (test *FileChangesControllerTest) TestEmptyingTheTrashOfAnUnknownDriveIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	err := (&FileChangesController{}).DeleteTrash(test.adminIdentity(), test.unknownDrive())
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
}

func (test *FileChangesControllerTest) TestARestoreOnAnUnknownDriveIsRefused() {
	os.Setenv("WHARF_CONFIG", test.settingsFile())
	_, err := (&FileChangesController{}).PostRestore(test.adminIdentity(), test.unknownDrive(), RestoreRequest{Ids: []string{"x"}})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(test.isNotShared(err))
}

func (test *FileChangesControllerTest) TestEveryChangeNeedsTheSettings() {
	os.Setenv("WHARF_CONFIG", "")
	controller := &FileChangesController{}
	_, folder := controller.PostFolders(test.adminIdentity(), test.unknownDrive(), NameRequest{})
	_, rename := controller.PostRename(test.adminIdentity(), test.unknownDrive(), NameRequest{})
	_, trash := controller.PostTrash(test.adminIdentity(), test.unknownDrive(), PathsRequest{})
	_, list := controller.GetTrash(test.adminIdentity(), test.unknownDrive())
	empty := controller.DeleteTrash(test.adminIdentity(), test.unknownDrive())
	_, restore := controller.PostRestore(test.adminIdentity(), test.unknownDrive(), RestoreRequest{})
	os.Unsetenv("WHARF_CONFIG")
	Assert.IsTrue(folder != nil && rename != nil && trash != nil)
	Assert.IsTrue(list != nil && empty != nil && restore != nil)
}
