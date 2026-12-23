package computer

import "net/http"

type Cookie struct{}

func (Cookie) name() string {
	return "wharf_session"
}

func (Cookie) protocolHeader() string {
	return "X-Forwarded-Proto"
}

func (Cookie) safeProtocol() string {
	return "https"
}

func (cookie Cookie) Read(request *http.Request) string {
	found, err := request.Cookie(cookie.name())
	if err != nil {
		return ""
	}
	return found.Value
}

func (cookie Cookie) Start(token string, request *http.Request) string {
	return cookie.line(token, int(Sessions{}.Lifetime().Seconds()), request)
}

func (cookie Cookie) End(request *http.Request) string {
	return cookie.line("", -1, request)
}

func (cookie Cookie) line(value string, seconds int, request *http.Request) string {
	made := http.Cookie{
		Name: cookie.name(), Value: value, Path: "/", MaxAge: seconds, HttpOnly: true, SameSite: http.SameSiteLaxMode,
		Secure: request.Header.Get(cookie.protocolHeader()) == cookie.safeProtocol(),
	}
	return made.String()
}
