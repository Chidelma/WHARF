package buckets

import (
	"errors"

	"wharf/remote"
)

type RemoteSentence struct{}

func (RemoteSentence) Of(err error) string {
	refusal := &remote.RemoteError{}
	errors.As(err, &refusal)
	return refusal.Sentence()
}
