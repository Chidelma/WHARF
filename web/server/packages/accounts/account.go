package accounts

type Account struct {
	Name  string `json:"name"`
	Admin bool   `json:"admin"`
}

func (account Account) named(name string) bool {
	return AccountName{}.Key(account.Name) == AccountName{}.Key(name)
}

func (account Account) marked(name string, admin bool) Account {
	if account.named(name) {
		account.Admin = admin
	}
	return account
}
