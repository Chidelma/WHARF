import (
	"net/http"

	"wharf/caller"
)

// @RequestRoute("/api/session")
// @Public
type SessionController struct {
}

// @GetRoute
func (controller *SessionController) GetSession(request *http.Request) SessionView {
	who := caller.FromRequest(request)
	return SessionView{Name: who.Name, Admin: who.Admin, Problem: who.Problem}
}
