package problem

import (
	"errors"
	"io/fs"
)

type Messages struct{}

func (Messages) NotShared() error {
	return &NotFound{Message: "this drive is not shared"}
}

func (Messages) NoSuchDrive() error {
	return &NotFound{Message: "the server is not connected to this network drive now"}
}

func (Messages) FolderMissing() error {
	return &NotFound{Message: "this folder does not exist"}
}

func (Messages) BadPath() error {
	return &BadRequest{Message: "this path is not allowed"}
}

func (Messages) NotAFolder() error {
	return &BadRequest{Message: "this is not a folder"}
}

func (Messages) Outside() error {
	return &Forbidden{Message: "this folder leads outside its drive"}
}

func (Messages) AdminOnly() error {
	return &Forbidden{Message: "only an admin can do this"}
}

func (Messages) Unreadable(reason string) error {
	return &Unreadable{Message: "the folder cannot be read: " + reason}
}

func (Messages) SignInFirst() error {
	return &Unauthorized{Message: "sign in first"}
}

func (Messages) VaultNotMade(reason error) error {
	return &Unreadable{Message: "the accounts cannot be saved: the vault folder cannot be made: " + OsError{}.Text(reason)}
}

func (Messages) NotAFile() error {
	return &BadRequest{Message: "this is not a file"}
}

func (Messages) Locked() error {
	return &Forbidden{Message: "this file is locked with a password"}
}

func (Messages) OpenFirst() error {
	return &Forbidden{Message: "Open one of the shared folders first. Nothing can be added next to them"}
}

func (Messages) EndsEarly() error {
	return &Unopened{Message: "this file cannot be opened: the file inside ends too early"}
}

func (Messages) NotInArchivesYet() error {
	return &Unopened{Message: "this file cannot be opened: files inside an archive cannot be downloaded from the Go back end yet"}
}

func (Messages) TooManyItems() error {
	return &Unopened{Message: "there are too many items to show"}
}

func (Messages) Unopened(reason string) error {
	return &Unopened{Message: "this file cannot be opened: " + reason}
}

func (Messages) InContainer() error {
	return &Forbidden{Message: "the files in an archive or a disk image are read-only"}
}

func (Messages) ReadOnly() error {
	return &Forbidden{Message: "this drive is shared for reading only"}
}

func (Messages) ViewOnly() error {
	return &Forbidden{Message: "you can only view this. Ask the person who shared it for the right to edit"}
}

func (Messages) LeftInPlace() error {
	return &Forbidden{Message: "Someone shared this with you, so you cannot rename, move or delete it. You can change what is inside, or make a copy"}
}

func (Messages) TheirTrash() error {
	return &Forbidden{Message: "What you delete here goes to the trash of the person who shared it"}
}

func (Messages) WholeDrive() error {
	return &Forbidden{Message: "Only the trash of My files can be emptied here"}
}

func (Messages) BadName() error {
	return &BadRequest{Message: "this name is not allowed"}
}

func (Messages) Clash(names []string) error {
	return &Conflict{Message: "an item with this name is already there", Clashes: names}
}

func (Messages) SharesNotSaved(reason error) error {
	return &Unreadable{Message: "the accounts cannot be saved: " + OsError{}.Text(reason)}
}

func (messages Messages) FromOs(err error) error {
	if errors.Is(err, fs.ErrNotExist) {
		return messages.FolderMissing()
	}
	return messages.Unreadable(OsError{}.Text(err))
}

func (Messages) NoSuchPerson() error {
	return &BadRequest{Message: "There is no account with this name"}
}

func (Messages) BadLevel() error {
	return &Unopened{Message: "this share level is not allowed"}
}

func (Messages) TooManyShares() error {
	return &Unopened{Message: "Share at most 10000 items at once"}
}

func (Messages) SettingsNotSaved(reason error) error {
	return &BadRequest{Message: "the settings file cannot be saved: " + OsError{}.Text(reason)}
}

func (Messages) BadAccess() error {
	return &Unopened{Message: "this drive access is not allowed"}
}

func (Messages) MirrorUsesDrive() error {
	return &Conflict{Message: "A mirror uses this drive. Stop the mirror first, then stop sharing the drive"}
}
