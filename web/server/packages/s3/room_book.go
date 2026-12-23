package s3

import (
	"encoding/json"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"syscall"
	"time"

	"wharf/changes"
	"wharf/uploads"
)

type RoomBook struct {
	folder string
	state  string
}

func (RoomBook) countAgainAfter() time.Duration {
	return 5 * time.Minute
}

func (RoomBook) holdStart() string {
	return "hold-"
}

func NewRoomBook(folder string, state string) RoomBook {
	return RoomBook{folder: folder, state: state}
}

func (book RoomBook) Reserve(bytes uint64, limit uint64) (Hold, error) {
	hold := Hold{book: book, bytes: bytes}
	err := book.locked(func() error {
		return book.take(&hold, limit)
	})
	return hold, err
}

func (book RoomBook) Give(hold Hold, kept bool) error {
	return book.locked(func() error {
		return errors.Join(book.add(hold.bytes, kept), os.Remove(hold.file.Name()), hold.file.Close())
	})
}

func (book RoomBook) locked(work func() error) error {
	return changes.NewFileLock(filepath.Join(book.state, "lock")).Hold(work)
}

func (book RoomBook) take(hold *Hold, limit uint64) error {
	used := book.used()
	held, err := book.held()
	if err != nil {
		return err
	}
	used = book.recounted(used, used+held+hold.bytes > limit)
	err = book.check(used, used+held+hold.bytes, limit)
	if err != nil {
		return err
	}
	hold.file, err = book.holdFile(hold.bytes)
	return err
}

func (book RoomBook) recounted(used uint64, full bool) uint64 {
	if full {
		return book.count()
	}
	return used
}

func (book RoomBook) check(used uint64, wanted uint64, limit uint64) error {
	if wanted > limit {
		return Faults{}.NoRoom(uploads.SizeText{}.Of(used), uploads.SizeText{}.Of(limit))
	}
	return nil
}

func (book RoomBook) used() uint64 {
	known, fresh := book.known()
	if !fresh {
		return book.count()
	}
	return known.Used
}

func (book RoomBook) known() (RoomUse, bool) {
	use := RoomUse{}
	data, readErr := os.ReadFile(book.useFile())
	err := errors.Join(readErr, json.Unmarshal(data, &use))
	return use, err == nil && time.Since(time.Unix(use.Counted, 0)) < book.countAgainAfter()
}

func (book RoomBook) useFile() string {
	return filepath.Join(book.state, "used.json")
}

func (book RoomBook) count() uint64 {
	total := uint64(0)
	_ = filepath.WalkDir(book.folder, func(_ string, entry fs.DirEntry, err error) error {
		total += book.sizeOf(entry, err)
		return nil
	})
	book.keep(RoomUse{Used: total, Counted: time.Now().Unix()})
	return total
}

func (book RoomBook) sizeOf(entry fs.DirEntry, failed error) uint64 {
	info, err := book.counted(entry, failed)
	return book.sizeWhen(info, err)
}

func (RoomBook) counted(entry fs.DirEntry, failed error) (fs.FileInfo, error) {
	if failed != nil || !entry.Type().IsRegular() || strings.HasSuffix(entry.Name(), ObjectWriter{}.ending()) {
		return nil, fs.ErrNotExist
	}
	return entry.Info()
}

func (RoomBook) sizeWhen(info fs.FileInfo, err error) uint64 {
	if err != nil {
		return 0
	}
	return uint64(info.Size())
}

func (book RoomBook) keep(use RoomUse) {
	data, _ := json.Marshal(use)
	_ = changes.AtomicText{}.Write(book.useFile(), string(data))
}

func (book RoomBook) add(bytes uint64, kept bool) error {
	use, fresh := book.known()
	if kept && fresh {
		book.keep(RoomUse{Used: use.Used + bytes, Counted: use.Counted})
	}
	return nil
}

func (book RoomBook) held() (uint64, error) {
	entries, err := os.ReadDir(book.state)
	total := uint64(0)
	for _, entry := range entries {
		total += book.heldAs(entry.Name())
	}
	return total, err
}

func (book RoomBook) heldAs(name string) uint64 {
	if !strings.HasPrefix(name, book.holdStart()) {
		return 0
	}
	return book.heldBy(filepath.Join(book.state, name))
}

func (book RoomBook) heldBy(name string) uint64 {
	file, err := os.OpenFile(name, os.O_RDONLY, 0)
	if err != nil {
		return 0
	}
	defer file.Close()
	return book.ownedBytes(file, syscall.Flock(int(file.Fd()), syscall.LOCK_EX|syscall.LOCK_NB))
}

func (book RoomBook) ownedBytes(file *os.File, free error) uint64 {
	if free == nil {
		_ = os.Remove(file.Name())
		return 0
	}
	return book.written(file.Name())
}

func (RoomBook) written(name string) uint64 {
	text, _ := os.ReadFile(name)
	bytes, _ := strconv.ParseUint(string(text), 10, 64)
	return bytes
}

func (book RoomBook) holdFile(bytes uint64) (*os.File, error) {
	file, err := os.CreateTemp(book.state, book.holdStart())
	if err != nil {
		return nil, err
	}
	_, err = file.WriteString(strconv.FormatUint(bytes, 10))
	return file, errors.Join(err, syscall.Flock(int(file.Fd()), syscall.LOCK_EX))
}
