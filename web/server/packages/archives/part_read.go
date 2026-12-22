package archives

import (
	"io"

	"wharf/problem"
)

type PartRead struct{}

func (reads PartRead) Of(source io.Reader, wanted uint64) ([]byte, error) {
	data, err := io.ReadAll(io.LimitReader(source, int64(wanted)))
	if err != nil {
		return nil, ArchiveFailure{}.Of(err)
	}
	return data, reads.checkLength(data, wanted)
}

func (PartRead) checkLength(data []byte, wanted uint64) error {
	if uint64(len(data)) != wanted {
		return problem.Messages{}.EndsEarly()
	}
	return nil
}
