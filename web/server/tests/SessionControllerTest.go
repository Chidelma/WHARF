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
	Assert.Equals(false, view.Machine)
}

func (test *SessionControllerTest) TestPostSessionWithoutSettingsIsRefused() {
	request := httptest.NewRequest(http.MethodPost, "/api/session", nil)
	_, err := (&SessionController{}).PostSession(SignInRequest{Name: "someone", Password: "not a password"}, request)
	Assert.Equals("WHARF_CONFIG does not name the settings file (server.json)", err.Error())
}

func (test *SessionControllerTest) TestDeleteSessionWithoutSettingsIsRefused() {
	request := httptest.NewRequest(http.MethodDelete, "/api/session", nil)
	_, err := (&SessionController{}).DeleteSession(request)
	Assert.Equals("WHARF_CONFIG does not name the settings file (server.json)", err.Error())
}
