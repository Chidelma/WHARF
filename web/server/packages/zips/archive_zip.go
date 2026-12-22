package zips

import (
	"io"
	"time"

	"wharf/archives"
)

type ArchiveZip struct {
	entries ZipEntry
}

func NewArchiveZip(entries ZipEntry) ArchiveZip {
	return ArchiveZip{entries: entries}
}

func (made ArchiveZip) Write(file string, members []archives.ArchiveMember) error {
	return archives.ArchiveLibrary{}.Each(file, members, made.add)
}

func (made ArchiveZip) add(member archives.ArchiveMember, content io.Reader) error {
	if member.Entry.Folder {
		return made.entries.Folder(member.Path, made.changed(member.Entry))
	}
	return made.addFile(member, content)
}

func (made ArchiveZip) addFile(member archives.ArchiveMember, content io.Reader) error {
	out, err := made.entries.File(member.Path, made.changed(member.Entry))
	if err != nil {
		return err
	}
	_, err = io.CopyN(out, content, int64(member.Entry.SizeBytes))
	return err
}

func (ArchiveZip) changed(entry archives.TreeEntry) time.Time {
	if entry.ModifiedSeconds == nil {
		return time.Unix(0, 0)
	}
	return time.Unix(*entry.ModifiedSeconds, 0)
}
