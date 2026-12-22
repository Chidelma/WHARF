package problem

func (Messages) BadAppName() error {
	return &BadRequest{Message: "an app name has 3 to 32 small letters, numbers or dashes, and starts and ends with a letter or a number"}
}

func (Messages) NoSuchApp() error {
	return &NotFound{Message: "there is no app with this name"}
}

func (Messages) NoSuchKey() error {
	return &NotFound{Message: "there is no key with this name in this security group"}
}

func (Messages) NameTaken() error {
	return &Conflict{Message: "this name is already used, choose another one"}
}

func (Messages) BadPrefix() error {
	return &BadRequest{Message: "a folder for a key is a plain path inside the bucket, such as production/, with no leading /, no . or .. parts and no \\"}
}

func (Messages) BadAddress(text string) error {
	return &BadRequest{Message: "\"" + text + "\" is not an address or a network, such as 192.168.1.20 or 192.168.1.0/24"}
}

func (Messages) OpenForPeople() error {
	return &Conflict{Message: "this drive is open for people, so an app cannot use it. A drive is for people or for apps, not both: choose another drive, or close this one for people first"}
}

func (Messages) AppFolderInUse(app string) error {
	return &Conflict{Message: "the folder Apps/" + app + " on this drive already has files. Rename or move that folder first, or choose another name"}
}

func (Messages) AppFolderNotMade(reason error) error {
	return &Unreadable{Message: "the accounts cannot be saved: the folder of the app cannot be made: " + OsError{}.Text(reason)}
}

func (Messages) AppsUnreadable(reason error) error {
	return &Unreadable{Message: "the accounts cannot be read: " + OsError{}.Text(reason)}
}

func (Messages) AppsNotSaved(reason error) error {
	return &Unreadable{Message: "the accounts cannot be saved: " + OsError{}.Text(reason)}
}

func (Messages) NegativeBytes() error {
	return &Unopened{Message: "a size is a number of bytes, 0 or more"}
}
