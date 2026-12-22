import (
	"net/http"
	"net/http/httptest"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type SessionControllerTest struct {
	behaviors *BehaviorContext
}

func (test *SessionControllerTest) TestGetSessionWithoutSettingsShowsTheProblem() {
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	view := (&SessionController{}).GetSession(request)
	Assert.Equals("WHARF_CONFIG does not name the settings file (server.json)", view.Problem)
	Assert.Equals(false, view.Admin)
}
