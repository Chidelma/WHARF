package apps

import (
	"crypto/rand"
	"encoding/hex"
	"strings"
)

type AppKey struct{}

func (AppKey) start() string {
	return "WH"
}

func (AppKey) accessBytes() int {
	return 9
}

func (AppKey) secretBytes() int {
	return 32
}

func (key AppKey) Access() string {
	return key.start() + strings.ToUpper(key.random(key.accessBytes()))
}

func (key AppKey) Secret() string {
	return key.random(key.secretBytes())
}

func (AppKey) random(count int) string {
	bytes := make([]byte, count)
	rand.Read(bytes)
	return hex.EncodeToString(bytes)
}
