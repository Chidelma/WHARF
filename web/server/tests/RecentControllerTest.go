import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type RecentControllerTest struct {
	behaviors *BehaviorContext
}

func (test *RecentControllerTest) TestRecentNeedsAName() {
	folder, _ := os.MkdirTemp("", "wharf-recent-test")
	file := filepath.Join(folder, "server.json")
	_ = os.WriteFile(file, []byte(`{"shared_drives":[]}`), 0o600)
	os.Setenv("WHARF_CONFIG", file)
	_, err := (&RecentController{}).GetRecent(Identity{User: "admin", Roles: []string{"Admin"}}, "0123456789abcdef")
	os.Unsetenv("WHARF_CONFIG")
	var refused *problem.Unauthorized
	Assert.IsTrue(errors.As(err, &refused))
}

func (test *RecentControllerTest) TestRecentWithoutSettingsFails() {
	_, err := (&RecentController{}).GetRecent(Identity{User: "ada", Name: "ada", Roles: []string{"Person"}}, "0123456789abcdef")
	Assert.IsTrue(err != nil)
}
