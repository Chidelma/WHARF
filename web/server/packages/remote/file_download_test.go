package remote_test

import (
	"context"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"

	"wharf/testkit"
)

func TestAFileIsDownloaded(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Put("a b/ü.txt", "hello")
	target := filepath.Join(t.TempDir(), "got")
	object, err := filesAt(bucket).Download("a b/ü.txt", target)
	testkit.NewCheck(t).NoError(err)
	head, _, _ := filesAt(bucket).Head("a b/ü.txt")
	data, _ := os.ReadFile(target)
	testkit.NewCheck(t).True(object == head && string(data) == "hello")
}

func TestABusyServiceIsAskedAgainForADownload(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Put("a", "hello")
	bucket.Refuse["GET"] = 503
	_, err := filesAt(bucket).WithPause(testkit.NoPause).Download("a", filepath.Join(t.TempDir(), "got"))
	testkit.NewCheck(t).True(err != nil && bucket.Count("GET") == 3)
	bucket.Refuse["GET"] = 403
	_, err = filesAt(bucket).WithPause(testkit.NoPause).Download("a", filepath.Join(t.TempDir(), "got"))
	testkit.NewCheck(t).True(err != nil && bucket.Count("GET") == 4)
}

func TestADownloadThatEndsEarlyIsAFailure(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(writer http.ResponseWriter, _ *http.Request) {
		writer.Header().Set("Content-Length", "10")
		writer.Write([]byte("half"))
	}))
	defer server.Close()
	files := storeAt(server.URL, "photos", "us-east-1").Files(context.Background()).WithPause(testkit.NoPause)
	_, err := files.Download("a", filepath.Join(t.TempDir(), "got"))
	testkit.NewCheck(t).True(err != nil)
}

func TestAPlaceThatCannotBeWrittenIsNotAskedAgain(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Put("a", "hello")
	_, err := filesAt(bucket).Download("a", filepath.Join(t.TempDir(), "none", "got"))
	testkit.NewCheck(t).True(os.IsNotExist(err) && bucket.Count("GET") == 1)
	_, err = storeAt("http://bad host", "photos", "us-east-1").Files(context.Background()).WithPause(testkit.NoPause).Download("a", "x")
	testkit.NewCheck(t).True(err != nil)
}
