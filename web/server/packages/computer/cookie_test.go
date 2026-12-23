package computer_test

import (
	"net/http"
	"net/http/httptest"
	"testing"

	"wharf/computer"
	"wharf/testkit"
)

func visit() *http.Request {
	return httptest.NewRequest(http.MethodPost, "/api/session", nil)
}

func TestTheCookieIsReadByItsName(t *testing.T) {
	request := visit()
	testkit.NewCheck(t).Equal("", computer.Cookie{}.Read(request))
	request.Header.Add("Cookie", "other=1; wharf_session=abc")
	testkit.NewCheck(t).Equal("abc", computer.Cookie{}.Read(request))
}

func TestScriptsOnThePageCannotReadTheCookie(t *testing.T) {
	testkit.NewCheck(t).Equal("wharf_session=abc; Path=/; Max-Age=43200; HttpOnly; SameSite=Lax", computer.Cookie{}.Start("abc", visit()))
}

func TestTheCookieIsOnlyForHttpsWhenTheVisitIs(t *testing.T) {
	request := visit()
	request.Header.Set("X-Forwarded-Proto", "https")
	testkit.NewCheck(t).Equal("wharf_session=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Lax", computer.Cookie{}.End(request))
}
