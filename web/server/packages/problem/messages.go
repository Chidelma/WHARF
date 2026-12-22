package problem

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
	return &NotSaved{Message: "the accounts cannot be saved: the vault folder cannot be made: " + OsError{}.Text(reason)}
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
