package buckets

import (
	"strings"

	"wharf/problem"
)

type BucketPrivacy struct {
	mirror bool
}

func (BucketPrivacy) private() string {
	return "Vaults"
}

func (privacy BucketPrivacy) Check(path string) error {
	if privacy.hides(path) {
		return problem.Messages{}.FolderMissing()
	}
	return nil
}

func (privacy BucketPrivacy) Shows(folder string, name string) bool {
	return folder != "" || !privacy.hides(name)
}

func (privacy BucketPrivacy) hides(path string) bool {
	first, _, _ := strings.Cut(path, "/")
	return privacy.mirror && strings.EqualFold(first, privacy.private())
}
