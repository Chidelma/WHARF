package computer

import (
	"time"

	"wharf/problem"
)

type Door struct {
	login    Login
	sessions Sessions
	attempts Attempts
}

func NewDoor(login Login, folder string, now func() time.Time) Door {
	return Door{login: login, sessions: NewSessions(folder, now), attempts: NewAttempts(folder, now)}
}

func (door Door) SignIn(name string, password string, source string) (string, error) {
	err := door.ready(source)
	if err != nil {
		return "", err
	}
	err = door.verify(name, password, source)
	if err != nil {
		return "", err
	}
	return door.sessions.Start()
}

func (door Door) SignOut(token string) error {
	return door.sessions.End(token)
}

func (door Door) ready(source string) error {
	if !door.login.IsOn() {
		return problem.Messages{}.ComputerSignInOff()
	}
	return door.attempts.Take(source)
}

func (door Door) verify(name string, password string, source string) error {
	if !door.login.Matches(name, password) {
		return problem.Messages{}.WrongPassword()
	}
	return door.attempts.Clear(source)
}
