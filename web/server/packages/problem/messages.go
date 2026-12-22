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

func (Messages) OneAtATime() error {
	return &Unopened{Message: "Download the items of an archive one at a time"}
}

func (Messages) TooManyForZip() error {
	return &Unopened{Message: "Choose at most 10000 items for one zip"}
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

func (Messages) BadSetting(reason error) error {
	return &BadRequest{Message: reason.Error()}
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

func (Messages) BadBucketName(name string) error {
	return &BadRequest{Message: "\"" + name + "\" cannot be a bucket name: use 3 to 63 lower-case letters, digits, dots or hyphens, starting and ending with a letter or digit"}
}

func (Messages) BadBucketLabel() error {
	return &BadRequest{Message: "Enter a name of 1 to 64 characters."}
}

func (Messages) BadEndpoint() error {
	return &BadRequest{Message: "The endpoint must start with https:// or http://."}
}

func (Messages) BadEndpointPort(ports string) error {
	return &BadRequest{Message: "Wharf can reach a bucket only on port " + ports + ". Use one of these ports."}
}

func (Messages) NoProfile(name string, file string) error {
	return &BadRequest{Message: "The server has no AWS profile \"" + name + "\". Add it to " + file + " on the server, then try again:\n\n[" + name + "]\naws_access_key_id = YOUR_ACCESS_KEY_ID\naws_secret_access_key = YOUR_SECRET_ACCESS_KEY"}
}

func (Messages) FromProfile(name string, profile string) error {
	return &BadRequest{Message: "\"" + name + "\" comes from the AWS profile \"" + profile + "\". It shows while that account has it, so it cannot be disconnected."}
}

func (Messages) MirrorUsesBucket() error {
	return &Conflict{Message: "A mirror uses this bucket. Stop the mirror first, then disconnect the bucket"}
}

func (Messages) StorageRefused(sentence string) error {
	return &BadGateway{Message: sentence}
}

func (Messages) TooManyHosts() error {
	return &Unopened{Message: "Wharf can reach at most 64 storage hosts. Disconnect a bucket first."}
}

func (Messages) LocalhostName() error {
	return &BadRequest{Message: "Write 127.0.0.1 instead of localhost in the endpoint."}
}

func (Messages) BadClashRule() error {
	return &BadRequest{Message: "this answer to a name clash is not allowed"}
}

func (Messages) WrongHash() error {
	return &BadRequest{Message: "the uploaded bytes do not match the file"}
}

func (Messages) UploadTooLong() error {
	return &BadRequest{Message: "the upload is longer than the file"}
}

func (Messages) UploadNotComplete() error {
	return &Conflict{Message: "the upload is not complete"}
}

func (Messages) UploadTooSlow() error {
	return &Unreadable{Message: "the drive needs too long to save this file, so nothing was saved. Copy the file to the drive in another way"}
}

func (Messages) FileTooLarge(size string, limit string) error {
	return &TooLarge{Message: "this file has " + size + ". The largest file allowed here is " + limit}
}

func (Messages) OneVersion() error {
	return &Forbidden{Message: "A second copy cannot be kept next to a shared file. Choose Replace, or put the copy in My files"}
}

func (Messages) BadSearchNumber() error {
	return &BadRequest{Message: "a search number must be 0 or more"}
}

func (Messages) NoSuchAccount() error {
	return &NotFound{Message: "there is no account with this name"}
}

func (Messages) UsedByApps(group string) error {
	return &Conflict{Message: "the security group " + group + " keeps its files on this drive, so it cannot be opened for people. A drive is for people or for apps, not both"}
}

func (Messages) AccountsNotSaved(reason error) error {
	return &Unreadable{Message: "the accounts cannot be saved: " + OsError{}.Text(reason)}
}

func (Messages) AccountsUnreadable(reason error) error {
	return &Unreadable{Message: "the accounts cannot be read: " + OsError{}.Text(reason)}
}

func (Messages) VaultsFolderNotMade(reason error) error {
	return &Unreadable{Message: "the accounts cannot be saved: the Vaults folder cannot be made: " + OsError{}.Text(reason)}
}
