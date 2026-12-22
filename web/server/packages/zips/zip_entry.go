package zips

import (
	"archive/zip"
	"io"
	"io/fs"
	"time"
)

type ZipEntry struct {
	writer *zip.Writer
}

func NewZipEntry(writer *zip.Writer) ZipEntry {
	return ZipEntry{writer: writer}
}

func (ZipEntry) folderMode() fs.FileMode {
	return fs.ModeDir | 0o755
}

func (ZipEntry) fileMode() fs.FileMode {
	return 0o644
}

func (ZipEntry) firstYear() int {
	return 1980
}

func (ZipEntry) lastYear() int {
	return 2107
}

func (entries ZipEntry) Folder(name string, changed time.Time) error {
	_, err := entries.create(name+"/", entries.folderMode(), changed)
	return err
}

func (entries ZipEntry) File(name string, changed time.Time) (io.Writer, error) {
	return entries.create(name, entries.fileMode(), changed)
}

func (entries ZipEntry) create(name string, mode fs.FileMode, changed time.Time) (io.Writer, error) {
	header := &zip.FileHeader{Name: name, Method: zip.Store, Modified: entries.stamp(changed.UTC())}
	header.SetMode(mode)
	return entries.writer.CreateHeader(header)
}

func (entries ZipEntry) stamp(changed time.Time) time.Time {
	if changed.Year() < entries.firstYear() || changed.Year() > entries.lastYear() {
		return time.Date(entries.firstYear(), time.January, 1, 0, 0, 0, 0, time.UTC)
	}
	return changed
}
