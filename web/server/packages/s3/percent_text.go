package s3

import (
	"encoding/hex"
	"regexp"
	"strings"
	"unicode/utf8"
)

type PercentText struct{}

func (PercentText) escape() *regexp.Regexp {
	return regexp.MustCompile("%[0-9A-Fa-f]{2}")
}

func (text PercentText) Decode(raw string) string {
	decoded := text.escape().ReplaceAllStringFunc(raw, text.byteOf)
	return strings.ToValidUTF8(decoded, string(utf8.RuneError))
}

func (PercentText) byteOf(escape string) string {
	data, _ := hex.DecodeString(escape[1:])
	return string(data)
}
