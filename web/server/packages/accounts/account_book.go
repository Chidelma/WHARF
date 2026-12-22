package accounts

import "slices"

type AccountBook struct {
	Accounts []Account `json:"accounts"`
}

func (book AccountBook) Find(name string) (Account, bool) {
	key := AccountName{}.Key(name)
	index := slices.IndexFunc(book.Accounts, func(account Account) bool {
		return AccountName{}.Key(account.Name) == key
	})
	if index < 0 {
		return Account{}, false
	}
	return book.Accounts[index], true
}

func (book AccountBook) With(account Account) AccountBook {
	return AccountBook{Accounts: append(slices.Clone(book.Accounts), account)}
}

func (book AccountBook) Marked(name string, admin bool) AccountBook {
	accounts := slices.Clone(book.Accounts)
	for index := range accounts {
		accounts[index] = accounts[index].marked(name, admin)
	}
	return AccountBook{Accounts: accounts}
}

func (book AccountBook) Without(name string) AccountBook {
	return AccountBook{Accounts: slices.DeleteFunc(slices.Clone(book.Accounts), func(account Account) bool {
		return account.named(name)
	})}
}
