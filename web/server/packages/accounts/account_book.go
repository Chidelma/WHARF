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
