package computer

import (
	"net/http"
	"time"

	"wharf/caller"
	"wharf/settings"
)

type Desk struct {
	login Login
}

func NewDesk(login Login) Desk {
	return Desk{login: login}
}

func OpenDesk() Desk {
	return NewDesk(SystemLogin())
}

func (desk Desk) SignIn(request *http.Request, name string, password string) (*http.Response, error) {
	found, err := settings.FromEnvironment()
	if err != nil {
		return nil, err
	}
	source := caller.NewFinder(found).Source(request)
	token, err := NewDoor(desk.login, found.Folder, time.Now).SignIn(name, password, source)
	if err != nil {
		return nil, err
	}
	return desk.answer(Cookie{}.Start(token, request)), nil
}

func (desk Desk) SignOut(request *http.Request) (*http.Response, error) {
	found, err := settings.FromEnvironment()
	if err != nil {
		return nil, err
	}
	err = NewDoor(desk.login, found.Folder, time.Now).SignOut(Cookie{}.Read(request))
	return desk.answer(Cookie{}.End(request)), err
}

func (Desk) answer(cookie string) *http.Response {
	header := http.Header{}
	header.Set("Set-Cookie", cookie)
	return &http.Response{StatusCode: http.StatusNoContent, Header: header, Body: http.NoBody}
}
