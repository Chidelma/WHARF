import (
	"net/http"

	"wharf/people"
)

// @RequestRoute("/api/session")
// @Public
type SessionController struct {
}

// @GetRoute
func (controller *SessionController) GetSession(request *http.Request) SessionView {
	who := people.FromRequest(request)
	return SessionView{Name: who.Name, Admin: who.Admin, Problem: who.Problem}
}
