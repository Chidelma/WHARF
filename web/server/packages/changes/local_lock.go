package changes

import (
	"crypto/sha256"
	"encoding/hex"
	"os"
	"path/filepath"
)

type LocalLock struct{}

func (LocalLock) folderName() string {
	return "wharf-locks"
}

func (LocalLock) ending() string {
	return ".lock"
}

func (locks LocalLock) For(path string) FileLock {
	sum := sha256.Sum256([]byte(path))
	return NewFileLock(filepath.Join(os.TempDir(), locks.folderName(), hex.EncodeToString(sum[:])+locks.ending()))
}
