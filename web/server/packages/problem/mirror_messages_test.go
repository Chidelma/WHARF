package problem_test

import (
	"errors"
	"testing"

	"wharf/problem"
	"wharf/testkit"
)

func TestMirrorMessagesHaveTheirKinds(t *testing.T) {
	var bad *problem.BadRequest
	var missing *problem.NotFound
	messages := problem.MirrorMessages{}
	testkit.NewCheck(t).True(errors.As(messages.UnknownMirror(), &missing))
	testkit.NewCheck(t).True(errors.As(messages.SettingsBroken("x"), &bad) && errors.As(messages.DriveMissing("d"), &bad))
	testkit.NewCheck(t).True(errors.As(messages.DriveInUse("d"), &bad) && errors.As(messages.BucketInUse("b"), &bad))
	testkit.NewCheck(t).True(errors.As(messages.BucketNotEmpty("b"), &bad) && errors.As(messages.BucketClaimed("b"), &bad))
	testkit.NewCheck(t).True(errors.As(messages.ReadOnlyDrive("d"), &bad) && errors.As(messages.MissingProfile("p"), &bad))
}
