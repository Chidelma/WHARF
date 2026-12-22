package s3

import (
	"encoding/hex"
	"fmt"
	"strings"
	"unicode/utf8"
)

type KeyCode struct{}

func (KeyCode) plain() string {
	return "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.~/"
}

func (code KeyCode) URL(text string) string {
	return strings.Join(code.urlBytes(text), "")
}

func (code KeyCode) urlBytes(text string) []string {
	parts := []string{}
	for _, letter := range []byte(text) {
		parts = append(parts, code.urlByte(letter))
	}
	return parts
}

func (KeyCode) Token(key string) string {
	return hex.EncodeToString([]byte(key))
}

func (code KeyCode) KeyOfToken(token string) (string, error) {
	data, err := hex.DecodeString(token)
	return string(data), code.checked(data, err)
}

func (code KeyCode) urlByte(letter byte) string {
	if strings.IndexByte(code.plain(), letter) >= 0 {
		return string(rune(letter))
	}
	return fmt.Sprintf("%%%02X", letter)
}

func (KeyCode) checked(data []byte, err error) error {
	if err != nil || !utf8.Valid(data) {
		return Faults{}.BadToken()
	}
	return nil
}
