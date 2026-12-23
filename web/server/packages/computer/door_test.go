package computer_test

import (
	"errors"
	"testing"

	"wharf/computer"
	"wharf/problem"
	"wharf/testkit"
)

const rightWord = "the right word"

func fixed() computer.Login {
	return computer.NewLogin("kestrel", func(_ string, password string) bool { return password == rightWord })
}

func TestTheRightPasswordStartsASession(t *testing.T) {
	folder, held := t.TempDir(), newClock()
	door := computer.NewDoor(fixed(), folder, held.now)
	token, err := door.SignIn("kestrel", rightWord, "phone")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(computer.NewSessions(folder, held.now).Knows(token))
	testkit.NewCheck(t).NoError(door.SignOut(token))
	testkit.NewCheck(t).True(!computer.NewSessions(folder, held.now).Knows(token))
}

func TestAWrongPasswordStartsNothing(t *testing.T) {
	_, err := computer.NewDoor(fixed(), t.TempDir(), newClock().now).SignIn("kestrel", "guess", "phone")
	var refused *problem.Forbidden
	testkit.NewCheck(t).True(errors.As(err, &refused))
}

func TestFiveWrongPasswordsAlsoStopTheRightOne(t *testing.T) {
	door := computer.NewDoor(fixed(), t.TempDir(), newClock().now)
	for range 5 {
		door.SignIn("kestrel", "guess", "phone")
	}
	_, err := door.SignIn("kestrel", rightWord, "phone")
	testkit.NewCheck(t).True(isFull(err))
}

func TestADoorWithoutALoginSaysSo(t *testing.T) {
	_, err := computer.NewDoor(computer.Login{}, t.TempDir(), newClock().now).SignIn("kestrel", rightWord, "phone")
	var clash *problem.Conflict
	testkit.NewCheck(t).True(errors.As(err, &clash))
}
