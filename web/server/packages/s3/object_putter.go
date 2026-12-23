package s3

import (
	"errors"
	"io"
	"io/fs"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"time"

	"wharf/changes"
)

type ObjectPutter struct {
	visit Visit
}

func (ObjectPutter) emptyETag() string {
	return `"d41d8cd98f00b204e9800998ecf8427e"`
}

func NewObjectPutter(visit Visit) ObjectPutter {
	return ObjectPutter{visit: visit}
}

func (putter ObjectPutter) Put(request *http.Request, key string, body string) (*http.Response, error) {
	err := putter.visit.Place.CheckWrites()
	if err != nil {
		return nil, err
	}
	return putter.choose(request, key, body)
}

func (putter ObjectPutter) choose(request *http.Request, key string, body string) (*http.Response, error) {
	switch {
	case (CopySource{}).Present(request.Header):
		return putter.copy(request, key)
	case (KeyPath{}).IsFolderKey(key):
		return putter.folder(request, key, body)
	}
	return putter.object(request, key, body)
}

func (putter ObjectPutter) object(request *http.Request, key string, body string) (*http.Response, error) {
	path, details, err := putter.asked(request, key)
	if err != nil {
		return nil, err
	}
	record, err := putter.stored(path, details, body)
	if err != nil {
		return nil, err
	}
	return Replies{}.WithETag(record.ETag), nil
}

func (putter ObjectPutter) asked(request *http.Request, key string) (KeyPath, PutDetails, error) {
	path, err := ParseKeyPath(key)
	if err != nil {
		return KeyPath{}, PutDetails{}, err
	}
	details, err := ReadPutDetails(request.Header)
	return path, details, err
}

func (putter ObjectPutter) stored(path KeyPath, details PutDetails, body string) (NoteRecord, error) {
	room := NewRoom(putter.visit.Place)
	err := room.CheckLength(details)
	if err != nil {
		return NoteRecord{}, err
	}
	file, err := os.Open(body)
	if err != nil {
		return NoteRecord{}, err
	}
	defer file.Close()
	hold, err := room.Hold(details.Length)
	if err != nil {
		return NoteRecord{}, err
	}
	record, err := putter.write(path, BodyOpener{}.Open(file, details, putter.visit.Proof), details)
	hold.Release(err == nil)
	return record, err
}

func (putter ObjectPutter) write(path KeyPath, source io.Reader, details PutDetails) (NoteRecord, error) {
	root, err := changes.OpenDriveRoot(putter.visit.Place.Folder)
	if err != nil {
		return NoteRecord{}, err
	}
	writer, err := OpenObjectWriter(root.Real(), path)
	if err != nil {
		return NoteRecord{}, err
	}
	return writer.Save(source, details)
}

func (putter ObjectPutter) folder(request *http.Request, key string, body string) (*http.Response, error) {
	path, details, err := putter.asked(request, key)
	if err != nil {
		return nil, err
	}
	err = putter.checkEmpty(details, body)
	if err != nil {
		return nil, err
	}
	root, err := changes.OpenDriveRoot(putter.visit.Place.Folder)
	if err != nil {
		return nil, err
	}
	_, err = KeyFolders{}.Make(root.Real(), path.Parts())
	return Replies{}.WithETag(putter.emptyETag()), err
}

func (putter ObjectPutter) checkEmpty(details PutDetails, body string) error {
	file, err := os.Open(body)
	if err != nil {
		return err
	}
	defer file.Close()
	count, err := io.Copy(io.Discard, BodyOpener{}.Open(file, details, putter.visit.Proof))
	if err != nil {
		return err
	}
	return Verdict{}.Refuse(count != 0, Faults{}.FolderWithBody())
}

func (putter ObjectPutter) copy(request *http.Request, key string) (*http.Response, error) {
	source, err := putter.Source(request.Header)
	if err != nil {
		return nil, err
	}
	path, details, err := putter.asked(request, key)
	if err != nil {
		return nil, err
	}
	record, err := putter.copied(putter.planned(request.Header, details, source), path)
	if err != nil {
		return nil, err
	}
	return Replies{}.Copied("CopyObjectResult", record.ETag, time.Unix(0, int64(record.Modified))), nil
}

func (putter ObjectPutter) Source(headers http.Header) (string, error) {
	source, err := ReadCopySource(headers)
	if err != nil {
		return "", err
	}
	err = putter.visit.Place.CheckBucket(source.Bucket)
	if err != nil {
		return "", err
	}
	err = putter.visit.Place.CheckKey(source.Key)
	if err != nil {
		return "", err
	}
	return NewObjectReader(putter.visit.Place).File(source.Key)
}

func (putter ObjectPutter) planned(headers http.Header, details PutDetails, source string) CopyPlan {
	replace := strings.EqualFold(headers.Get("X-Amz-Metadata-Directive"), "REPLACE")
	return CopyPlan{Source: source, Meta: putter.metaFor(replace, details, source), Replace: replace}
}

func (putter ObjectPutter) metaFor(replace bool, details PutDetails, source string) map[string]string {
	if replace {
		return details.Meta
	}
	record, _ := NewNotes(putter.visit.Place.Folder).Read(source)
	return record.Meta
}

func (putter ObjectPutter) copied(plan CopyPlan, path KeyPath) (NoteRecord, error) {
	target := filepath.Join(append([]string{putter.visit.Place.Folder}, path.Parts()...)...)
	return putter.copyTo(plan, path, putter.sameFile(plan.Source, target))
}

func (ObjectPutter) sameFile(source string, target string) fs.FileInfo {
	from, fromErr := os.Stat(source)
	to, toErr := os.Stat(target)
	if errors.Join(fromErr, toErr) != nil || !os.SameFile(from, to) {
		return nil
	}
	return from
}

func (putter ObjectPutter) copyTo(plan CopyPlan, path KeyPath, same fs.FileInfo) (NoteRecord, error) {
	switch {
	case same != nil && !plan.Replace:
		return NoteRecord{}, Faults{}.CopyOntoItself()
	case same != nil:
		return putter.renote(plan, same)
	}
	return putter.duplicate(plan.Source, path, plan.Meta)
}

func (putter ObjectPutter) renote(plan CopyPlan, info fs.FileInfo) (NoteRecord, error) {
	notes := NewNotes(putter.visit.Place.Folder)
	record := NoteRecord{Size: info.Size(), Modified: uint64(info.ModTime().UnixNano()), ETag: ETag{}.Of(notes, plan.Source, info), Meta: plan.Meta}
	return record, NewNoteWriter(putter.visit.Place.Folder).Ahead(plan.Source, plan.Source, record)
}

func (putter ObjectPutter) duplicate(source string, path KeyPath, meta map[string]string) (NoteRecord, error) {
	file, size, err := SourceFile{}.Open(source)
	if err != nil {
		return NoteRecord{}, err
	}
	defer file.Close()
	hold, err := NewRoom(putter.visit.Place).Hold(size)
	if err != nil {
		return NoteRecord{}, err
	}
	record, err := putter.write(path, io.NewSectionReader(file, 0, size), PutDetails{Meta: meta})
	hold.Release(err == nil)
	return record, err
}
