package problem

import (
	"errors"
	"fmt"
	"strings"
	"syscall"
	"unicode"
	"unicode/utf8"
)

type OsError struct{}

func (OsError) Text(err error) string {
	var number syscall.Errno
	if !errors.As(err, &number) {
		return err.Error()
	}
	return fmt.Sprintf("%s (os error %d)", OsError{}.sentence(number.Error()), int(number))
}

func (OsError) sentence(text string) string {
	first, size := utf8.DecodeRuneInString(text)
	return string(unicode.ToUpper(first)) + strings.TrimSpace(text[size:])
}
