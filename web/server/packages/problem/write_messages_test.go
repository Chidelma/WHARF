package problem_test

import (
	"errors"
	"os"
	"syscall"
	"testing"

	"wharf/problem"
	"wharf/testkit"
)

func TestWriteRefusalsAreForbidden(t *testing.T) {
	messages := problem.Messages{}
	for _, err := range []error{messages.InContainer(), messages.ReadOnly(), messages.ViewOnly(), messages.LeftInPlace(), messages.TheirTrash(), messages.WholeDrive()} {
		var refused *problem.Forbidden
		testkit.NewCheck(t).True(errors.As(err, &refused))
	}
}

func TestABadNameIsABadRequest(t *testing.T) {
	var bad *problem.BadRequest
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.BadName(), &bad))
}

func TestAClashNamesTheItems(t *testing.T) {
	var clash *problem.Conflict
	err := problem.Messages{}.Clash([]string{"a.txt"})
	testkit.NewCheck(t).True(errors.As(err, &clash))
	testkit.NewCheck(t).Equal("an item with this name is already there", err.Error())
	testkit.NewCheck(t).Equal("a.txt", clash.Clashes[0])
}

func TestUnsavedSharesAreNotSaved(t *testing.T) {
	var unsaved *problem.Unreadable
	err := problem.Messages{}.SharesNotSaved(errors.New("disk full"))
	testkit.NewCheck(t).True(errors.As(err, &unsaved))
	testkit.NewCheck(t).Equal("the accounts cannot be saved: disk full", err.Error())
}

func TestOsErrorsBecomeMessages(t *testing.T) {
	missing := problem.Messages{}.FromOs(os.ErrNotExist)
	denied := problem.Messages{}.FromOs(&os.PathError{Op: "open", Path: "x", Err: syscall.EACCES})
	testkit.NewCheck(t).Equal("this folder does not exist", missing.Error())
	testkit.NewCheck(t).Equal("the folder cannot be read: Permission denied (os error 13)", denied.Error())
}

func TestAStrangerIsABadRequest(t *testing.T) {
	var bad *problem.BadRequest
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.NoSuchPerson(), &bad))
}

func TestBadLevelsAndTooManySharesCannotBeOpened(t *testing.T) {
	var level *problem.Unopened
	var many *problem.Unopened
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.BadLevel(), &level))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.TooManyShares(), &many))
}

func TestDriveSharingMessagesHaveTheirKinds(t *testing.T) {
	var bad *problem.BadRequest
	var access *problem.Unopened
	var clash *problem.Conflict
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.SettingsNotSaved(errors.New("full")), &bad))
	testkit.NewCheck(t).Equal("the settings file cannot be saved: full", bad.Message)
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.BadAccess(), &access))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.MirrorUsesDrive(), &clash))
}

func TestBucketMessagesHaveTheirKinds(t *testing.T) {
	var bad *problem.BadRequest
	var clash *problem.Conflict
	var gateway *problem.BadGateway
	var unopened *problem.Unopened
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.BadBucketName("x"), &bad))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.BadBucketLabel(), &bad))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.BadEndpoint(), &bad))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.BadEndpointPort("80"), &bad))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.NoProfile("p", "/f"), &bad))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.FromProfile("n", "p"), &bad))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.MirrorUsesBucket(), &clash))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.TooManyHosts(), &unopened))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.LocalhostName(), &bad))
	testkit.NewCheck(t).True(errors.As(problem.Messages{}.StorageRefused("far"), &gateway))
	testkit.NewCheck(t).Equal("far", gateway.Error())
}
