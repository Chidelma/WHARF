package problem_test

import (
	"errors"
	"testing"

	"wharf/problem"
	"wharf/testkit"
)

func TestUploadMessagesHaveTheirKinds(t *testing.T) {
	var bad *problem.BadRequest
	var clash *problem.Conflict
	var refused *problem.Forbidden
	var broken *problem.Unreadable
	var large *problem.TooLarge
	messages := problem.Messages{}
	testkit.NewCheck(t).True(errors.As(messages.BadClashRule(), &bad) && errors.As(messages.WrongHash(), &bad))
	testkit.NewCheck(t).True(errors.As(messages.UploadTooLong(), &bad) && errors.As(messages.UploadNotComplete(), &clash))
	testkit.NewCheck(t).True(errors.As(messages.OneVersion(), &refused) && errors.As(messages.UploadTooSlow(), &broken))
	testkit.NewCheck(t).True(errors.As(messages.FileTooLarge("6 bytes", "5 bytes"), &large))
	testkit.NewCheck(t).Equal("this file has 6 bytes. The largest file allowed here is 5 bytes", large.Error())
}
