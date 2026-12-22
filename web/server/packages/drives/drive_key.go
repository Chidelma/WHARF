package drives

import (
	"crypto/sha256"
	"encoding/hex"
)

type DriveKey struct{}

func (DriveKey) length() int {
	return 16
}

func (key DriveKey) Of(path string) string {
	sum := sha256.Sum256([]byte(path))
	return hex.EncodeToString(sum[:])[:key.length()]
}
