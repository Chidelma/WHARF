package problem_test

import (
	"errors"
	"testing"

	"wharf/problem"
	"wharf/testkit"
)

func TestComputerMessagesHaveTheirKinds(t *testing.T) {
	var clash *problem.Conflict
	var refused *problem.Forbidden
	var many *problem.TooMany
	messages := problem.Messages{}
	testkit.NewCheck(t).True(errors.As(messages.ComputerSignInOff(), &clash) && errors.As(messages.WrongPassword(), &refused))
	testkit.NewCheck(t).True(errors.As(messages.ComputerReadOnly(), &refused) && errors.As(messages.TooManyAttempts(), &many))
	testkit.NewCheck(t).Equal("too many wrong passwords, try again in one minute", many.Error())
}
