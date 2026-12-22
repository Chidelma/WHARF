package accounts_test

import (
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"

	"wharf/accounts"
	"wharf/testkit"
)

func usable(name string) bool {
	_, err := accounts.AccountName{}.CheckNetwork(name)
	return err == nil
}

func TestAMailAddressIsAUsableName(t *testing.T) {
	testkit.NewCheck(t).True(usable("ada.lovelace+home@example.com"))
}

func TestANameIsTrimmed(t *testing.T) {
	name, _ := accounts.AccountName{}.CheckNetwork("  Ada  ")
	testkit.NewCheck(t).Equal("Ada", name)
}

func TestLettersOfOtherLanguagesAreUsable(t *testing.T) {
	testkit.NewCheck(t).True(usable("Zoë Ńwàchukwu"))
}

func TestASlashIsRefused(t *testing.T) {
	_, err := accounts.AccountName{}.CheckNetwork(" ../ada ")
	testkit.NewCheck(t).Equal(`the network gave the name "../ada", and Wharf cannot use it for a folder`, err.Error())
}

func TestANameMustStartAndEndWithALetterOrNumber(t *testing.T) {
	testkit.NewCheck(t).True(!usable(".ada"))
	testkit.NewCheck(t).True(!usable("ada-"))
}

func TestAnEmptyNameIsRefused(t *testing.T) {
	testkit.NewCheck(t).True(!usable("   "))
}

func TestALongNameIsRefused(t *testing.T) {
	testkit.NewCheck(t).True(usable(strings.Repeat("a", 120)))
	testkit.NewCheck(t).True(!usable(strings.Repeat("a", 121)))
}

func TestDeviceNamesAreRefused(t *testing.T) {
	testkit.NewCheck(t).True(!usable("CON"))
	testkit.NewCheck(t).True(!usable("nul.example"))
	testkit.NewCheck(t).True(!usable("com1"))
	testkit.NewCheck(t).True(!usable("LPTx"))
	testkit.NewCheck(t).True(usable("comet"))
}

func TestTheKeyIsTrimmedAndLowerCase(t *testing.T) {
	testkit.NewCheck(t).Equal("ada", accounts.AccountName{}.Key(" ADA "))
}

func TestABookFindsANameWithoutCase(t *testing.T) {
	book := accounts.AccountBook{Accounts: []accounts.Account{{Name: "Ada"}}}
	found, ok := book.Find("ADA")
	testkit.NewCheck(t).True(ok)
	testkit.NewCheck(t).Equal("Ada", found.Name)
	_, ok = book.Find("bea")
	testkit.NewCheck(t).True(!ok)
}

func TestANewPersonIsSavedLikeTheRustServer(t *testing.T) {
	folder, drive := t.TempDir(), t.TempDir()
	_, err := accounts.NewAccountStore(folder).Visit("Ada", []string{drive})
	testkit.NewCheck(t).NoError(err)
	data, _ := os.ReadFile(filepath.Join(folder, "accounts.json"))
	testkit.NewCheck(t).Equal("{\n  \"accounts\": [\n    {\n      \"name\": \"Ada\",\n      \"admin\": false\n    }\n  ]\n}", string(data))
	info, _ := os.Stat(filepath.Join(folder, "accounts.json"))
	testkit.NewCheck(t).True(info.Mode().Perm() == 0o600)
}

func TestAnOldVaultFolderIsUsedAgain(t *testing.T) {
	folder, drive := t.TempDir(), t.TempDir()
	os.MkdirAll(filepath.Join(drive, "Vaults", "Ada"), 0o755)
	os.WriteFile(filepath.Join(drive, "Vaults", "Ada", "old.txt"), []byte("x"), 0o644)
	_, err := accounts.NewAccountStore(folder).Visit("Ada", []string{drive})
	testkit.NewCheck(t).NoError(err)
	_, err = os.Stat(filepath.Join(drive, "Vaults", "Ada", "old.txt"))
	testkit.NewCheck(t).NoError(err)
}

func TestManyFirstVisitsAtOnceMakeOnePerson(t *testing.T) {
	folder, drive := t.TempDir(), t.TempDir()
	store := accounts.NewAccountStore(folder)
	var group sync.WaitGroup
	for range 8 {
		group.Add(1)
		go func() {
			defer group.Done()
			store.Visit("Ada", []string{drive})
		}()
	}
	group.Wait()
	book, _ := store.Book()
	testkit.NewCheck(t).True(len(book.Accounts) == 1)
}

func TestNoAccountIsMadeWhenTheFolderCannotBeMade(t *testing.T) {
	folder := t.TempDir()
	_, err := accounts.NewAccountStore(folder).Visit("Ada", []string{"/no/such/drive"})
	testkit.NewCheck(t).True(strings.HasPrefix(err.Error(), "the accounts cannot be saved: the vault folder cannot be made: "))
	book, _ := accounts.NewAccountStore(folder).Book()
	testkit.NewCheck(t).True(len(book.Accounts) == 0)
}

func TestABrokenAccountsFileIsReported(t *testing.T) {
	folder := t.TempDir()
	os.WriteFile(filepath.Join(folder, "accounts.json"), []byte("{"), 0o600)
	_, err := accounts.NewAccountStore(folder).Visit("Ada", []string{t.TempDir()})
	testkit.NewCheck(t).True(strings.HasPrefix(err.Error(), "the accounts cannot be saved: "))
}

func TestAnUnreadableAccountsFileIsReported(t *testing.T) {
	folder := t.TempDir()
	os.Mkdir(filepath.Join(folder, "accounts.json"), 0o755)
	_, err := accounts.NewAccountStore(folder).Book()
	testkit.NewCheck(t).True(err != nil)
}

func TestAClosedSettingsFolderCannotTakeTheLock(t *testing.T) {
	folder := t.TempDir()
	os.Chmod(folder, 0o500)
	defer os.Chmod(folder, 0o755)
	_, err := accounts.NewAccountStore(folder).Visit("Ada", []string{t.TempDir()})
	testkit.NewCheck(t).True(err != nil)
}

func TestASettingsFolderThatIsAFileCannotTakeTheLock(t *testing.T) {
	file := filepath.Join(t.TempDir(), "file")
	os.WriteFile(file, []byte("x"), 0o600)
	_, err := accounts.NewAccountStore(filepath.Join(file, "inner")).Visit("Ada", []string{t.TempDir()})
	testkit.NewCheck(t).True(err != nil)
}

func TestABadNameIsRefusedBeforeAnyFileWork(t *testing.T) {
	folder := t.TempDir()
	_, err := accounts.NewAccountStore(folder).Visit("a/b", []string{t.TempDir()})
	testkit.NewCheck(t).True(err != nil)
	_, err = os.Stat(filepath.Join(folder, "accounts.lock"))
	testkit.NewCheck(t).True(os.IsNotExist(err))
}

func TestAKnownPersonIsFoundAgain(t *testing.T) {
	folder, drive := t.TempDir(), t.TempDir()
	store := accounts.NewAccountStore(folder)
	store.Visit("Ada", []string{drive})
	found, err := store.Visit("ADA", []string{drive})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("Ada", found.Name)
}

func TestAnAccountsFileThatCannotBeWrittenIsReported(t *testing.T) {
	folder := t.TempDir()
	os.Mkdir(filepath.Join(folder, "accounts.new"), 0o755)
	_, err := accounts.NewAccountStore(folder).Visit("Ada", []string{t.TempDir()})
	testkit.NewCheck(t).True(strings.HasPrefix(err.Error(), "the accounts cannot be saved: "))
}

func TestAPrivateFileCannotBeWrittenUnderAFile(t *testing.T) {
	file := filepath.Join(t.TempDir(), "file")
	os.WriteFile(file, []byte("x"), 0o600)
	err := accounts.NewPrivateFile(filepath.Join(file, "inner", "accounts.json")).Write(accounts.AccountBook{})
	testkit.NewCheck(t).True(err != nil)
}

func TestAMissingPrivateFileReadsAsNothing(t *testing.T) {
	book := accounts.AccountBook{}
	testkit.NewCheck(t).NoError(accounts.NewPrivateFile(filepath.Join(t.TempDir(), "none.json")).Read(&book))
}

func TestTheVaultsFolderIsOnTheDrive(t *testing.T) {
	testkit.NewCheck(t).Equal(filepath.Join("/drive", "Vaults"), accounts.VaultFolder{}.OnDrive("/drive"))
}

func storeWith(t *testing.T, text string) (accounts.AccountStore, string) {
	folder := t.TempDir()
	testkit.NewCheck(t).NoError(os.WriteFile(filepath.Join(folder, "accounts.json"), []byte(text), 0o600))
	return accounts.NewAccountStore(folder), folder
}

func TestAChangeMarksAndRemovesAccountsByAnyLetterCase(t *testing.T) {
	store, _ := storeWith(t, `{"accounts":[{"name":"Ada"},{"name":"Bea"}]}`)
	testkit.NewCheck(t).NoError(store.Change(func(book accounts.AccountBook) accounts.AccountBook {
		return book.Marked("ada", true).Without("BEA")
	}))
	book, err := store.Book()
	testkit.NewCheck(t).True(err == nil && len(book.Accounts) == 1 && book.Accounts[0].Admin)
}

func TestAChangeThatCannotBeReadOrSavedIsReported(t *testing.T) {
	keep := func(book accounts.AccountBook) accounts.AccountBook { return book }
	broken, _ := storeWith(t, `{`)
	testkit.NewCheck(t).True(strings.HasPrefix(broken.Change(keep).Error(), "the accounts cannot be saved"))
	locked, folder := storeWith(t, `{}`)
	testkit.NewCheck(t).NoError(os.Mkdir(filepath.Join(folder, "accounts.new"), 0o700))
	testkit.NewCheck(t).True(strings.HasPrefix(locked.Change(keep).Error(), "the accounts cannot be saved"))
	gone := accounts.NewAccountStore(filepath.Join(folder, "accounts.json", "below"))
	testkit.NewCheck(t).True(strings.HasPrefix(gone.Change(keep).Error(), "the accounts cannot be saved"))
}

func TestTheVaultsFolderOfADriveIsMade(t *testing.T) {
	drive := t.TempDir()
	testkit.NewCheck(t).NoError(accounts.VaultFolder{}.MakeOnDrive(drive))
	info, err := os.Stat(filepath.Join(drive, "Vaults"))
	testkit.NewCheck(t).True(err == nil && info.IsDir())
}
