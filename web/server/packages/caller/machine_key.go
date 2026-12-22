package caller

import (
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

type MachineKey struct{}

func (MachineKey) Start() string {
	return "wharf_"
}

func (MachineKey) File() string {
	return "admin.key"
}

func (MachineKey) randomBytes() int {
	return 32
}

func (MachineKey) notAKey() error {
	return errors.New("admin.key does not hold a Wharf key; remove it, and Wharf makes a new one")
}

func (keys MachineKey) Open(folder string) (string, error) {
	text, err := keys.readOrMake(filepath.Join(folder, keys.File()))
	if err != nil {
		return "", err
	}
	return keys.checked(strings.TrimSpace(text))
}

func (MachineKey) Matches(key string, given string) bool {
	want := sha256.Sum256([]byte(key))
	got := sha256.Sum256([]byte(given))
	return subtle.ConstantTimeCompare(want[:], got[:]) == 1
}

func (keys MachineKey) checked(text string) (string, error) {
	if !strings.HasPrefix(text, keys.Start()) {
		return "", keys.notAKey()
	}
	return text, nil
}

func (keys MachineKey) readOrMake(path string) (string, error) {
	data, err := os.ReadFile(path)
	if errors.Is(err, fs.ErrNotExist) {
		return keys.make(path)
	}
	return string(data), err
}

func (keys MachineKey) make(path string) (string, error) {
	err := keys.place(path, keys.Start()+keys.fresh()+"\n")
	data, readErr := os.ReadFile(path)
	return string(data), errors.Join(keys.unlessTaken(err), readErr)
}

func (keys MachineKey) fresh() string {
	random := make([]byte, keys.randomBytes())
	rand.Read(random)
	return hex.EncodeToString(random)
}

func (MachineKey) place(path string, text string) error {
	file, err := os.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o600)
	if err != nil {
		return err
	}
	_, err = file.WriteString(text)
	return errors.Join(err, file.Sync(), file.Close())
}

func (MachineKey) unlessTaken(err error) error {
	if errors.Is(err, fs.ErrExist) {
		return nil
	}
	return err
}
