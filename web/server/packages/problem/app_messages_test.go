package problem_test

import (
	"errors"
	"syscall"
	"testing"

	"wharf/problem"
	"wharf/testkit"
)

func TestAppMessagesHaveTheirKinds(t *testing.T) {
	var bad *problem.BadRequest
	var missing *problem.NotFound
	var clash *problem.Conflict
	var unreadable *problem.Unreadable
	var unopened *problem.Unopened
	messages := problem.Messages{}
	check := testkit.NewCheck(t)
	check.True(errors.As(messages.BadAppName(), &bad))
	check.True(errors.As(messages.NegativeBytes(), &unopened))
	check.True(errors.As(messages.BadSearchNumber(), &bad))
	check.True(errors.As(messages.NoSuchAccount(), &missing))
	check.True(errors.As(messages.UsedByApps("photos"), &clash))
	check.True(errors.As(messages.AccountsNotSaved(syscall.EACCES), &unreadable))
	check.True(errors.As(messages.AccountsUnreadable(syscall.EACCES), &unreadable))
	check.True(errors.As(messages.VaultsFolderNotMade(syscall.EACCES), &unreadable))
	check.True(errors.As(messages.BadPrefix(), &bad))
	check.True(errors.As(messages.BadAddress("x"), &bad))
	check.True(errors.As(messages.NoSuchApp(), &missing))
	check.True(errors.As(messages.NoSuchKey(), &missing))
	check.True(errors.As(messages.NameTaken(), &clash))
	check.True(errors.As(messages.OpenForPeople(), &clash))
	check.True(errors.As(messages.AppFolderInUse("photos"), &clash))
	check.True(errors.As(messages.AppFolderNotMade(syscall.EACCES), &unreadable))
	check.True(errors.As(messages.AppsUnreadable(syscall.EACCES), &unreadable))
	check.True(errors.As(messages.AppsNotSaved(syscall.EACCES), &unreadable))
}

func TestAppMessagesNameTheirSubject(t *testing.T) {
	check := testkit.NewCheck(t)
	messages := problem.Messages{}
	check.Equal(`"x" is not an address or a network, such as 192.168.1.20 or 192.168.1.0/24`, messages.BadAddress("x").Error())
	check.Equal("the folder Apps/photos on this drive already has files. Rename or move that folder first, or choose another name", messages.AppFolderInUse("photos").Error())
}

func TestABadSettingKeepsItsReason(t *testing.T) {
	err := problem.Messages{}.BadSetting(errors.New("why"))
	var bad *problem.BadRequest
	testkit.NewCheck(t).True(errors.As(err, &bad))
	testkit.NewCheck(t).Equal("why", err.Error())
}
