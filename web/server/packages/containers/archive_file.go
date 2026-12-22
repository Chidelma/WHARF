package containers

import (
	"io"
	"net/http"
	"strconv"

	"wharf/archives"
	"wharf/preview"
)

type ArchiveFile struct{}

func (files ArchiveFile) Answer(place ArchivePlace, wanted preview.WantedFile) (*http.Response, error) {
	member, err := archives.ArchiveLibrary{}.File(place.File, place.Inner)
	if err != nil {
		return nil, err
	}
	part := preview.ByteRange{}.Of(wanted.Range, member.Entry.SizeBytes)
	headers := files.headers(place.Inner, wanted.Download, part)
	return preview.StreamedAnswer{}.Of(files.status(part), headers, int64(part.Length), files.writing(place.File, member, part)), nil
}

func (files ArchiveFile) headers(name string, download bool, part preview.ByteRange) http.Header {
	made := preview.FileHeaders{}.Of(name, download)
	made.Set("Content-Length", strconv.FormatUint(part.Length, 10))
	files.addRange(made, part)
	return made
}

func (ArchiveFile) addRange(header http.Header, part preview.ByteRange) {
	if part.Asked {
		header.Set("Content-Range", part.ContentRange())
	}
}

func (ArchiveFile) status(part preview.ByteRange) int {
	if part.Asked {
		return http.StatusPartialContent
	}
	return http.StatusOK
}

func (files ArchiveFile) writing(file string, member archives.ArchiveMember, part preview.ByteRange) func(io.Writer) error {
	return func(out io.Writer) error {
		return archives.ArchiveLibrary{}.Each(file, []archives.ArchiveMember{member}, files.cut(out, part))
	}
}

func (ArchiveFile) cut(out io.Writer, part preview.ByteRange) func(archives.ArchiveMember, io.Reader) error {
	return func(_ archives.ArchiveMember, content io.Reader) error {
		if _, err := io.CopyN(io.Discard, content, int64(part.From)); err != nil {
			return err
		}
		_, err := io.CopyN(out, content, int64(part.Length))
		return err
	}
}
