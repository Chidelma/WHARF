package changes

import (
	"errors"
	"syscall"

	"wharf/problem"
)

type Failure struct{}

func (Failure) Of(err error) error {
	var number syscall.Errno
	if errors.As(err, &number) {
		return problem.Messages{}.FromOs(err)
	}
	return err
}
