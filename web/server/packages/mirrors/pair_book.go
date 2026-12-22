package mirrors

import (
	"errors"
	"fmt"
	"log"
	"path/filepath"
	"slices"

	"wharf/accounts"
	"wharf/changes"
	"wharf/problem"
)

type PairBook struct {
	folder string
}

func NewPairBook(settingsFolder string) PairBook {
	return PairBook{folder: filepath.Join(settingsFolder, PairBook{}.folderName())}
}

func (PairBook) folderName() string {
	return "server-mirrors"
}

func (PairBook) version() uint32 {
	return 1
}

func (book PairBook) path() string {
	return filepath.Join(book.folder, "pairs.json")
}

func (book PairBook) Folder() string {
	return book.folder
}

func (book PairBook) PairFolder(id string) string {
	return filepath.Join(book.folder, "pairs", id)
}

func (book PairBook) Pairs() ([]Pair, error) {
	document := pairDocument{Version: book.version()}
	err := accounts.NewPrivateFile(book.path()).Read(&document)
	if err != nil {
		return nil, problem.MirrorMessages{}.SettingsBroken(problem.OsError{}.Text(err))
	}
	return book.plain(document.Pairs), book.known(document.Version)
}

func (book PairBook) NoteChange(folder string) {
	pairs, err := book.Pairs()
	book.report(errors.Join(err, book.wishChanged(pairs, folder)))
}

func (book PairBook) wishChanged(pairs []Pair, folder string) error {
	failures := []error{}
	for _, pair := range pairs {
		failures = append(failures, book.wishIfOverlapping(pair, folder))
	}
	return errors.Join(failures...)
}

func (book PairBook) wishIfOverlapping(pair Pair, folder string) error {
	if !pair.Overlaps(folder) {
		return nil
	}
	return NewWishes(book.PairFolder(pair.Id)).Ask(Wishes{}.Changed())
}

func (PairBook) report(err error) {
	if err != nil {
		log.Printf("wharf: cannot ask a mirror to copy a change: %v", err)
	}
}

func (book PairBook) Change(work func([]Pair) ([]Pair, error)) error {
	var outcome error
	held := changes.LocalLock{}.For(book.path()).Hold(func() error {
		outcome = book.changeLocked(work)
		return nil
	})
	return book.firstOf(outcome, book.saved(held))
}

func (book PairBook) ChangePair(id string, work func(*Pair) error) error {
	return book.Change(func(pairs []Pair) ([]Pair, error) {
		index := book.indexOf(pairs, id)
		if index < 0 {
			return pairs, problem.MirrorMessages{}.UnknownMirror()
		}
		return pairs, work(&pairs[index])
	})
}

func (book PairBook) WhileSame(pair Pair, work func() error) error {
	return changes.LocalLock{}.For(book.path()).Hold(func() error {
		_, same, err := book.current(pair)
		if err != nil || !same {
			return err
		}
		return work()
	})
}

func (book PairBook) current(pair Pair) (Pair, bool, error) {
	pairs, err := book.Pairs()
	index := book.indexOf(pairs, pair.Id)
	if err != nil || index < 0 {
		return Pair{}, false, err
	}
	return pairs[index], pairs[index].SameMirror(pair), nil
}

func (PairBook) indexOf(pairs []Pair, id string) int {
	return slices.IndexFunc(pairs, func(pair Pair) bool {
		return pair.Id == id
	})
}

func (book PairBook) changeLocked(work func([]Pair) ([]Pair, error)) error {
	pairs, err := book.Pairs()
	if err != nil {
		return err
	}
	pairs, err = work(pairs)
	if err != nil {
		return err
	}
	return book.saved(accounts.NewPrivateFile(book.path()).Write(pairDocument{Version: book.version(), Pairs: pairs}))
}

func (book PairBook) known(version uint32) error {
	if version != book.version() {
		return problem.MirrorMessages{}.SettingsBroken(fmt.Sprintf("the settings file has version %d, which this Wharf does not know", version))
	}
	return nil
}

func (PairBook) plain(pairs []Pair) []Pair {
	plain := []Pair{}
	for _, pair := range pairs {
		pair.ExtraIgnored = append([]string{}, pair.ExtraIgnored...)
		plain = append(plain, pair)
	}
	return plain
}

func (PairBook) saved(err error) error {
	if err != nil {
		return problem.MirrorMessages{}.SettingsBroken(problem.OsError{}.Text(err))
	}
	return nil
}

func (PairBook) firstOf(first error, second error) error {
	if first != nil {
		return first
	}
	return second
}
