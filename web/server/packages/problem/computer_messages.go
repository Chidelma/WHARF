package problem

func (Messages) ComputerSignInOff() error {
	return &Conflict{Message: "signing in with the account of the computer is not possible here: Wharf runs in a container, or this computer has no way to check a password. Use the command line with admin.key"}
}

func (Messages) WrongPassword() error {
	return &Forbidden{Message: "the name or the password is not right"}
}

func (Messages) TooManyAttempts() error {
	return &TooMany{Message: "too many wrong passwords, try again in one minute"}
}

func (Messages) ComputerReadOnly() error {
	return &Forbidden{Message: "the drives of this computer are read only in Wharf"}
}
