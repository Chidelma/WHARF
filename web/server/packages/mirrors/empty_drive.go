package mirrors

import (
	"io/fs"
	"os"
	"slices"

	"wharf/problem"
)

type EmptyDrive struct {
	drive string
	mark  RestoreMark
}

func NewEmptyDrive(drive string, pairId string) EmptyDrive {
	return EmptyDrive{drive: drive, mark: NewRestoreMark(drive, pairId)}
}

func (empty EmptyDrive) systemNames() []string {
	return []string{
		".DS_Store", ".Spotlight-V100", ".fseventsd", ".Trashes", ".TemporaryItems", ".DocumentRevisions-V100", ".VolumeIcon.icns",
		"._.DS_Store", "._.Trashes", "System Volume Information", "$RECYCLE.BIN", "lost+found", empty.mark.FileName(),
	}
}

func (empty EmptyDrive) Check() error {
	entries, err := os.ReadDir(empty.drive)
	if err != nil {
		return problem.MirrorMessages{}.DriveMissing(empty.drive)
	}
	if empty.holdsFiles(entries) && !empty.mark.Present() {
		return problem.MirrorMessages{}.DriveNotEmpty(empty.drive)
	}
	return nil
}

func (empty EmptyDrive) holdsFiles(entries []fs.DirEntry) bool {
	return slices.ContainsFunc(entries, func(entry fs.DirEntry) bool {
		return !slices.Contains(empty.systemNames(), entry.Name())
	})
}
