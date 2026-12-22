package problem_test

import (
	"errors"
	"testing"

	"wharf/problem"
	"wharf/testkit"
)

func TestNotSharedIsNotFound(t *testing.T) {
	var missing *problem.NotFound
	err := problem.Messages{}.NotShared()
	testkit.NewCheck(t).True(errors.As(err, &missing))
	testkit.NewCheck(t).Equal("this drive is not shared", err.Error())
}

func TestNoSuchDriveIsNotFound(t *testing.T) {
	testkit.NewCheck(t).Equal("the server is not connected to this network drive now", problem.Messages{}.NoSuchDrive().Error())
}

func TestFolderMissingIsNotFound(t *testing.T) {
	testkit.NewCheck(t).Equal("this folder does not exist", problem.Messages{}.FolderMissing().Error())
}

func TestBadPathIsABadRequest(t *testing.T) {
	var bad *problem.BadRequest
	err := problem.Messages{}.BadPath()
	testkit.NewCheck(t).True(errors.As(err, &bad))
	testkit.NewCheck(t).Equal("this path is not allowed", err.Error())
}

func TestNotAFolderIsABadRequest(t *testing.T) {
	testkit.NewCheck(t).Equal("this is not a folder", problem.Messages{}.NotAFolder().Error())
}

func TestOutsideIsForbidden(t *testing.T) {
	var refused *problem.Forbidden
	err := problem.Messages{}.Outside()
	testkit.NewCheck(t).True(errors.As(err, &refused))
	testkit.NewCheck(t).Equal("this folder leads outside its drive", err.Error())
}

func TestAdminOnlyIsForbidden(t *testing.T) {
	testkit.NewCheck(t).Equal("only an admin can do this", problem.Messages{}.AdminOnly().Error())
}

func TestUnreadableNamesTheReason(t *testing.T) {
	var broken *problem.Unreadable
	err := problem.Messages{}.Unreadable("permission denied")
	testkit.NewCheck(t).True(errors.As(err, &broken))
	testkit.NewCheck(t).Equal("the folder cannot be read: permission denied", err.Error())
}

func TestSignInFirstIsUnauthorized(t *testing.T) {
	var refused *problem.Unauthorized
	err := problem.Messages{}.SignInFirst()
	testkit.NewCheck(t).True(errors.As(err, &refused))
	testkit.NewCheck(t).Equal("sign in first", err.Error())
}

func TestVaultNotMadeNamesTheReason(t *testing.T) {
	var broken *problem.Unreadable
	err := problem.Messages{}.VaultNotMade(errors.New("disk full"))
	testkit.NewCheck(t).True(errors.As(err, &broken))
	testkit.NewCheck(t).Equal("the accounts cannot be saved: the vault folder cannot be made: disk full", err.Error())
}

func TestTooManyItemsCannotBeOpened(t *testing.T) {
	var unopened *problem.Unopened
	err := problem.Messages{}.TooManyItems()
	testkit.NewCheck(t).True(errors.As(err, &unopened))
	testkit.NewCheck(t).Equal("there are too many items to show", err.Error())
}

func TestAnUnopenedFileGivesItsReason(t *testing.T) {
	testkit.NewCheck(t).Equal("this file cannot be opened: broken", problem.Messages{}.Unopened("broken").Error())
}

func TestFileMessagesHaveTheirKinds(t *testing.T) {
	var bad *problem.BadRequest
	var refused *problem.Forbidden
	var unopened *problem.Unopened
	messages := problem.Messages{}
	testkit.NewCheck(t).True(errors.As(messages.NotAFile(), &bad))
	testkit.NewCheck(t).True(errors.As(messages.Locked(), &refused))
	testkit.NewCheck(t).True(errors.As(messages.OpenFirst(), &refused))
	testkit.NewCheck(t).True(errors.As(messages.EndsEarly(), &unopened))
	testkit.NewCheck(t).True(errors.As(messages.OneAtATime(), &unopened))
	testkit.NewCheck(t).True(errors.As(messages.TooManyForZip(), &unopened))
}
