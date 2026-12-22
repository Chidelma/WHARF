package mirrors

import (
	"path/filepath"
	"time"

	"wharf/accounts"
)

type StatusFile struct {
	path string
}

func NewStatusFile(pairFolder string) StatusFile {
	return StatusFile{path: filepath.Join(pairFolder, "status.json")}
}

func (file StatusFile) Read() MirrorStatus {
	status := MirrorStatus{State: MirrorStatus{}.Starting()}
	_ = accounts.NewPrivateFile(file.path).Read(&status)
	status.Problems = append([]string{}, status.Problems...)
	status.Clashes = append([]string{}, status.Clashes...)
	return status
}

func (file StatusFile) Changed() time.Time {
	return ModifiedTime{}.Of(file.path)
}

func (file StatusFile) Write(status MirrorStatus) error {
	return accounts.NewPrivateFile(file.path).Write(status)
}
