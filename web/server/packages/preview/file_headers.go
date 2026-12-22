package preview

import (
	"fmt"
	"net/http"
	"path"
	"strings"
)

type FileHeaders struct{}

func (FileHeaders) sandbox() string {
	return "sandbox; default-src 'none'; img-src 'self' data:; media-src 'self'; style-src 'unsafe-inline'"
}

func (FileHeaders) sameSiteFrame() string {
	return "frame-ancestors 'self'"
}

func (FileHeaders) plainLetters() string {
	return "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~"
}

func (headers FileHeaders) Of(file string, download bool) http.Header {
	made := http.Header{}
	made.Set("Content-Type", ContentKind{}.Of(file))
	made.Set("Accept-Ranges", "bytes")
	made.Set("X-Frame-Options", "SAMEORIGIN")
	made.Set("Cache-Control", "private, no-cache")
	made.Set("Content-Disposition", headers.disposition(file, download))
	made.Set("Content-Security-Policy", headers.policy(file))
	return made
}

func (headers FileHeaders) Archive(name string) http.Header {
	made := http.Header{}
	made.Set("Content-Type", ContentKind{}.Of(name))
	made.Set("X-Frame-Options", "SAMEORIGIN")
	made.Set("Cache-Control", "private, no-cache")
	made.Set("Content-Disposition", headers.disposition(name, true))
	made.Set("Content-Security-Policy", headers.sameSiteFrame())
	return made
}

func (headers FileHeaders) disposition(file string, download bool) string {
	return headers.kind(download) + "; filename*=UTF-8''" + headers.encoded(path.Base(file))
}

func (headers FileHeaders) policy(file string) string {
	if strings.EqualFold(path.Ext(file), ".pdf") {
		return headers.sameSiteFrame()
	}
	return headers.sandbox()
}

func (FileHeaders) kind(download bool) string {
	if download {
		return "attachment"
	}
	return "inline"
}

func (headers FileHeaders) encoded(name string) string {
	text := strings.Builder{}
	for _, letter := range []byte(name) {
		text.WriteString(headers.encodedByte(letter))
	}
	return text.String()
}

func (headers FileHeaders) encodedByte(letter byte) string {
	if strings.IndexByte(headers.plainLetters(), letter) >= 0 {
		return string(rune(letter))
	}
	return fmt.Sprintf("%%%02X", letter)
}
