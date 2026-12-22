package buckets

import (
	"io"
	"net/http"
	"strconv"
	"strings"

	"wharf/browse"
	"wharf/drives"
	"wharf/preview"
	"wharf/problem"
	"wharf/remote"
)

type BucketFiles struct {
	board BucketBoard
}

func NewBucketFiles(board BucketBoard) BucketFiles {
	return BucketFiles{board: board}
}

func (BucketFiles) mostItems() int {
	return 50000
}

func (files BucketFiles) Owns(id string) bool {
	return strings.HasPrefix(id, files.board.placePrefix())
}

func (files BucketFiles) Items(id string, path string) (browse.FolderView, error) {
	objects, privacy, err := files.open(id, path)
	if err != nil {
		return browse.FolderView{}, err
	}
	folder, err := objects.Folder(path, files.mostItems())
	if err != nil {
		return browse.FolderView{}, files.board.refused(err)
	}
	return browse.FolderView{Path: path, Items: files.itemsOf(folder.Entries, privacy, path), Truncated: folder.Truncated}, nil
}

func (files BucketFiles) Text(id string, path string) (preview.TextView, error) {
	objects, size, err := files.file(id, path)
	if err != nil {
		return preview.TextView{}, err
	}
	data, err := files.start(objects, path, size)
	return preview.TextReader{}.FromBytes(data, size), err
}

func (files BucketFiles) File(id string, path string, wanted preview.WantedFile) (*http.Response, error) {
	objects, _, err := files.file(id, path)
	if err != nil {
		return nil, err
	}
	opened, err := objects.Open(path, wanted.Range)
	if err != nil {
		return nil, files.board.refused(err)
	}
	return files.answerOf(opened, preview.FileHeaders{}.Of(path, wanted.Download)), nil
}

func (files BucketFiles) open(id string, path string) (remote.ObjectStore, BucketPrivacy, error) {
	bucket, _, err := files.board.find(id)
	if err != nil {
		return remote.ObjectStore{}, BucketPrivacy{}, err
	}
	privacy := BucketPrivacy{mirror: drives.LoadMirrorPairs(files.board.found.Folder).UseBucket(bucket.Endpoint, bucket.Bucket)}
	return files.board.storeOf(bucket).Objects(), privacy, privacy.Check(path)
}

func (files BucketFiles) file(id string, path string) (remote.ObjectStore, uint64, error) {
	if path == "" {
		return remote.ObjectStore{}, 0, problem.Messages{}.NotAFile()
	}
	objects, _, err := files.open(id, path)
	if err != nil {
		return objects, 0, err
	}
	size, found, err := objects.Size(path)
	return objects, size, files.present(found, err)
}

func (files BucketFiles) present(found bool, err error) error {
	if err == nil && !found {
		return problem.Messages{}.FolderMissing()
	}
	return files.board.refused(err)
}

func (files BucketFiles) start(objects remote.ObjectStore, path string, size uint64) ([]byte, error) {
	if size == 0 {
		return nil, nil
	}
	opened, err := objects.Open(path, "bytes=0-"+strconv.FormatUint(preview.TextReader{}.Limit()-1, 10))
	if err != nil {
		return nil, files.board.refused(err)
	}
	defer opened.Body.Close()
	return files.readStart(opened.Body)
}

func (BucketFiles) readStart(body io.Reader) ([]byte, error) {
	data, err := io.ReadAll(io.LimitReader(body, int64(preview.TextReader{}.Limit())))
	if err != nil {
		return nil, problem.Messages{}.Unreadable(err.Error())
	}
	return data, nil
}

func (files BucketFiles) answerOf(opened remote.OpenObject, header http.Header) *http.Response {
	files.setLength(header, opened.Length)
	return &http.Response{StatusCode: files.statusOf(opened.Range, header), Header: header, Body: opened.Body, ContentLength: opened.Length}
}

func (BucketFiles) setLength(header http.Header, length int64) {
	if length >= 0 {
		header.Set("Content-Length", strconv.FormatInt(length, 10))
	}
}

func (BucketFiles) statusOf(part string, header http.Header) int {
	if part == "" {
		return http.StatusOK
	}
	header.Set("Content-Range", part)
	return http.StatusPartialContent
}

func (files BucketFiles) itemsOf(entries []remote.ObjectEntry, privacy BucketPrivacy, path string) []browse.ItemView {
	items := []browse.ItemView{}
	for _, entry := range entries {
		items = files.added(items, entry, privacy.Shows(path, entry.Name))
	}
	return items
}

func (files BucketFiles) added(items []browse.ItemView, entry remote.ObjectEntry, shown bool) []browse.ItemView {
	if !shown {
		return items
	}
	kind := map[bool]string{true: "folder", false: "file"}[entry.Folder]
	return append(items, browse.ItemView{Name: entry.Name, Kind: kind, SizeBytes: entry.Size, ModifiedSeconds: entry.Modified, Hidden: strings.HasPrefix(entry.Name, ".")})
}
