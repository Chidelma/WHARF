import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type MirrorsControllerTest struct {
	behaviors *BehaviorContext
}

func (test *MirrorsControllerTest) useTestFiles() {
	folder, _ := os.MkdirTemp("", "wharf-mirrors-test")
	file := filepath.Join(folder, "server.json")
	_ = os.WriteFile(file, []byte(`{}`), 0o600)
	os.Setenv("HOME", folder)
	os.Setenv("AWS_SHARED_CREDENTIALS_FILE", filepath.Join(folder, "credentials"))
	os.Setenv("AWS_CONFIG_FILE", filepath.Join(folder, "config"))
	os.Setenv("WHARF_CONFIG", file)
}

func (test *MirrorsControllerTest) isMissing(err error) bool {
	var missing *problem.NotFound
	return errors.As(err, &missing)
}

func (test *MirrorsControllerTest) firstNews(roles []string) string {
	answer, _ := (&MirrorsController{}).GetWatch(Identity{Name: "ada", Roles: roles})
	target := make([]byte, 14)
	count, _ := answer.Body.Read(target)
	return string(target[:count])
}

func (test *MirrorsControllerTest) TestThereAreNoMirrorsYet() {
	test.useTestFiles()
	list, err := (&MirrorsController{}).GetMirrors()
	Assert.IsTrue(err == nil && len(list.Mirrors) == 0)
}

func (test *MirrorsControllerTest) TestAnUnknownMirrorIsNotFound() {
	test.useTestFiles()
	controller := &MirrorsController{}
	_, removed := controller.DeleteMirror("pair-9")
	_, synced := controller.PostSync("pair-9")
	_, allowed := controller.PostAllowDeletes("pair-9")
	_, used := controller.PostUseDrive("pair-9")
	_, paused := controller.PostPause("pair-9", PauseRequest{Paused: true})
	Assert.IsTrue(test.isMissing(removed) && test.isMissing(synced) && test.isMissing(allowed))
	Assert.IsTrue(test.isMissing(used) && test.isMissing(paused))
}

func (test *MirrorsControllerTest) TestAMirrorNeedsAKnownDrive() {
	test.useTestFiles()
	_, err := (&MirrorsController{}).PostMirrors(MirrorForm{Drive: "0123456789abcdef", Bucket: "bucket-x"})
	Assert.IsTrue(test.isMissing(err))
}

func (test *MirrorsControllerTest) TestARestoreNeedsASharedDrive() {
	test.useTestFiles()
	_, err := (&MirrorsController{}).PostRestore("pair-9", MirrorRestoreForm{Drive: "0123456789abcdef"})
	Assert.IsTrue(test.isMissing(err))
}

func (test *MirrorsControllerTest) TestAnAdminWatchesTheMirrors() {
	test.useTestFiles()
	Assert.Equals("event: mirrors", test.firstNews([]string{"Admin"}))
}

func (test *MirrorsControllerTest) TestMirrorsNeedTheSettings() {
	test.useTestFiles()
	os.Setenv("WHARF_CONFIG", "")
	_, err := (&MirrorsController{}).GetMirrors()
	_, news := (&MirrorsController{}).current()
	test.useTestFiles()
	Assert.IsTrue(err != nil && news != nil)
}
