import (
	"net/http"

	"wharf/computer"
	"wharf/people"
)

// @RequestRoute("/api/session")
// @Public
type SessionController struct {
}

// @GetRoute
func (controller *SessionController) GetSession(request *http.Request) SessionView {
	who := people.FromRequest(request)
	return SessionView{Name: who.Name, Admin: who.Admin, Machine: who.Machine, CanSignIn: computer.SystemLogin().IsOn(), Problem: who.Problem}
}

// @PostRoute
func (controller *SessionController) PostSession(
	// @FromBody
	wanted SignInRequest,
	request *http.Request) (*http.Response, error) {
	return computer.OpenDesk().SignIn(request, wanted.Name, wanted.Password)
}

// @DeleteRoute
func (controller *SessionController) DeleteSession(request *http.Request) (*http.Response, error) {
	return computer.OpenDesk().SignOut(request)
}
