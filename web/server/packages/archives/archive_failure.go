package archives

import "wharf/problem"

type ArchiveFailure struct{}

func (ArchiveFailure) Of(err error) error {
	return problem.Messages{}.Unopened(problem.OsError{}.Text(err))
}
