package s3

import (
	"errors"
	"io/fs"
	"testing"
)

type goneEntry struct {
	fs.DirEntry
}

func (goneEntry) Info() (fs.FileInfo, error) {
	return nil, errors.New("gone")
}

func TestAFileThatLeftWhileListingIsSkipped(t *testing.T) {
	listed := NewLister(t.TempDir(), ListQuery{}).object(FoundItem{Info: goneEntry{}})
	if len(listed) != 0 {
		t.Fatal("the file must be skipped")
	}
}
