package remote_test

import (
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"testing"

	"wharf/remote"
	"wharf/testkit"
)

type fakeObjects struct {
	asked []string
}

func (storage *fakeObjects) ServeHTTP(writer http.ResponseWriter, request *http.Request) {
	storage.asked = append(storage.asked, request.URL.RawQuery+"|"+request.Header.Get("Range"))
	answers := map[string]func(){
		"GET /photos":             func() { storage.list(writer, request.URL.Query().Get("continuation-token")) },
		"GET /broken":             func() { writer.Write([]byte("<ListBucketResult><Contents>")) },
		"HEAD /photos/a b(1).txt": func() { writer.Header().Set("Content-Length", "5") },
		"GET /photos/a b(1).txt":  func() { writer.Write([]byte("hello")) },
		"GET /photos/part.txt":    func() { storage.part(writer) },
		"HEAD /photos/none":       func() { writer.WriteHeader(404) },
		"HEAD /photos/locked":     func() { writer.WriteHeader(403) },
		"GET /photos/locked":      func() { writer.WriteHeader(403) },
	}
	answers[request.Method+" "+request.URL.Path]()
}

func (storage *fakeObjects) part(writer http.ResponseWriter) {
	writer.Header().Set("Content-Range", "bytes 1-2/5")
	writer.WriteHeader(206)
	writer.Write([]byte("el"))
}

func (storage *fakeObjects) list(writer http.ResponseWriter, token string) {
	pages := map[string]string{
		"":        "<ListBucketResult><CommonPrefixes><Prefix>trip/day/</Prefix></CommonPrefixes><Contents><Key>trip/</Key><Size>0</Size></Contents><Contents><Key>trip/a.jpg</Key><Size>7</Size><LastModified>2026-12-22T00:00:01.000Z</LastModified></Contents><NextContinuationToken>more/+=</NextContinuationToken></ListBucketResult>",
		"more/+=": "<ListBucketResult><Contents><Key>trip/b.jpg</Key><Size>9</Size><LastModified>soon</LastModified></Contents></ListBucketResult>",
	}
	writer.Write([]byte(pages[token]))
}

func objectsAt(t *testing.T, bucket string) (remote.ObjectStore, *fakeObjects) {
	storage := &fakeObjects{}
	server := httptest.NewServer(storage)
	t.Cleanup(server.Close)
	return storeAt(server.URL, bucket, "us-east-1").Objects(), storage
}

func TestAFolderListsItsFoldersAndFilesOverAllPages(t *testing.T) {
	objects, storage := objectsAt(t, "photos")
	folder, err := objects.Folder("trip", 100)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(folder.Entries) == 3 && !folder.Truncated)
	testkit.NewCheck(t).True(folder.Entries[0].Folder && folder.Entries[0].Name == "day")
	testkit.NewCheck(t).True(folder.Entries[1].Name == "a.jpg" && folder.Entries[1].Size == 7 && *folder.Entries[1].Modified == 1797897601)
	testkit.NewCheck(t).True(folder.Entries[2].Modified == nil)
	testkit.NewCheck(t).Equal("delimiter=%2F&list-type=2&prefix=trip%2F|", storage.asked[0])
}

func TestALongFolderIsCut(t *testing.T) {
	objects, _ := objectsAt(t, "photos")
	folder, err := objects.Folder("trip", 1)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(folder.Entries) == 1 && folder.Truncated)
}

func TestTheTopFolderHasNoPrefix(t *testing.T) {
	objects, storage := objectsAt(t, "photos")
	_, err := objects.Folder("", 1)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("delimiter=%2F&list-type=2&prefix=|", storage.asked[0])
}

func TestABrokenListIsARefusal(t *testing.T) {
	objects, _ := objectsAt(t, "broken")
	_, err := objects.Folder("", 10)
	refusal := &remote.RemoteError{}
	testkit.NewCheck(t).True(errors.As(err, &refusal))
}

func TestTheSizeOfAnObject(t *testing.T) {
	objects, _ := objectsAt(t, "photos")
	size, found, err := objects.Size("a b(1).txt")
	testkit.NewCheck(t).True(size == 5 && found && err == nil)
	_, found, err = objects.Size("none")
	testkit.NewCheck(t).True(!found && err == nil)
	_, _, err = objects.Size("locked")
	testkit.NewCheck(t).True(err != nil)
}

func TestAnObjectIsOpenedWholeOrInPart(t *testing.T) {
	objects, storage := objectsAt(t, "photos")
	whole, err := objects.Open("a b(1).txt", "")
	testkit.NewCheck(t).NoError(err)
	data, _ := io.ReadAll(whole.Body)
	testkit.NewCheck(t).Equal("hello", string(data))
	part, err := objects.Open("part.txt", "bytes=1-2")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("bytes 1-2/5", part.Range)
	testkit.NewCheck(t).Equal("|bytes=1-2", storage.asked[1])
	_, err = objects.Open("locked", "")
	testkit.NewCheck(t).True(err != nil)
}

func TestAnUnreachableStorageIsSaid(t *testing.T) {
	refusal := &remote.RemoteError{}
	far := storeAt("http://127.0.0.1:9", "photos", "us-east-1").Objects()
	_, listErr := far.Folder("", 1)
	_, _, sizeErr := far.Size("a")
	_, openErr := far.Open("a", "")
	testkit.NewCheck(t).True(errors.As(listErr, &refusal) && refusal.Unreachable)
	testkit.NewCheck(t).True(errors.As(sizeErr, &refusal) && refusal.Unreachable)
	testkit.NewCheck(t).True(errors.As(openErr, &refusal) && refusal.Unreachable)
	_, _, badErr := storeAt("http://[::1", "photos", "us-east-1").Objects().Size("a")
	testkit.NewCheck(t).True(errors.As(badErr, &refusal) && refusal.Unreachable)
}
