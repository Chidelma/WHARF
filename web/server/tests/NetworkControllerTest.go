import (
	"errors"
	"os"
	"path/filepath"

	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type NetworkControllerTest struct {
	behaviors *BehaviorContext
}

func (test *NetworkControllerTest) useTestNetwork() {
	folder, _ := os.MkdirTemp("", "wharf-network-test")
	settingsFile := filepath.Join(folder, "server.json")
	_ = os.WriteFile(settingsFile, []byte(`{}`), 0o600)
	os.Setenv("HOME", folder)
	os.Setenv("WHARF_CONFIG", settingsFile)
}

func (test *NetworkControllerTest) TestTheReportStartsEmpty() {
	test.useTestNetwork()
	report, err := (&NetworkController{}).GetNetwork()
	Assert.IsTrue(err == nil)
	Assert.IsTrue(report.PeopleFrom == nil && report.LastVisit == nil)
}

func (test *NetworkControllerTest) TestAHeaderIsSaved() {
	test.useTestNetwork()
	report, err := (&NetworkController{}).PostNetwork(NetworkRequest{Header: "Tailscale-User-Login", Proxies: []string{"127.0.0.1"}})
	Assert.IsTrue(err == nil)
	Assert.Equals("Tailscale-User-Login", report.PeopleFrom.Header)
}

func (test *NetworkControllerTest) TestABrowserHeaderIsRefused() {
	test.useTestNetwork()
	_, err := (&NetworkController{}).PostNetwork(NetworkRequest{Header: "User-Agent", Proxies: []string{"127.0.0.1"}})
	var refused *problem.BadRequest
	Assert.IsTrue(errors.As(err, &refused))
}

func (test *NetworkControllerTest) TestTheHeaderIsRemoved() {
	test.useTestNetwork()
	report, err := (&NetworkController{}).DeleteNetwork()
	Assert.IsTrue(err == nil)
	Assert.IsTrue(report.PeopleFrom == nil)
}
