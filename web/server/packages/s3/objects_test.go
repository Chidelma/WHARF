package s3_test

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/s3"
	"wharf/testkit"
)

func TestAFileIsReadWithItsDetails(t *testing.T) {
	set := newRig(t)
	got := set.object("/demo/a%20b.txt")
	set.expect(got, http.StatusOK, "hello")
	check := testkit.NewCheck(t)
	check.Equal("text/plain", got.header.Get("Content-Type"))
	check.True(strings.HasSuffix(got.header.Get("Etag"), `-1"`))
	check.True(got.header.Get("Last-Modified") != "" && got.header.Get("Server") == "Wharf")
}

func TestAHeadRequestGivesTheSizeAndNoBody(t *testing.T) {
	set := newRig(t)
	response := set.gateway.Object(set.signed(http.MethodHead, "/demo/a%20b.txt"))
	got := set.read(response)
	testkit.NewCheck(t).True(got.status == http.StatusOK && got.body == "" && response.ContentLength == 5)
}

func TestAPartOfAFileCanBeAsked(t *testing.T) {
	set := newRig(t)
	part := set.signed(http.MethodGet, "/demo/a%20b.txt")
	part.Header.Set("Range", "bytes=0-1")
	got := set.read(set.gateway.Object(part))
	testkit.NewCheck(t).True(got.status == http.StatusPartialContent && got.body == "he")
	many := set.signed(http.MethodGet, "/demo/a%20b.txt")
	many.Header.Set("Range", "bytes=0-1,3-4")
	set.expect(set.read(set.gateway.Object(many)), http.StatusOK, "hello")
}

func TestAFileThatDidNotChangeIsNotSentAgain(t *testing.T) {
	set := newRig(t)
	first := set.object("/demo/a%20b.txt")
	again := set.signed(http.MethodGet, "/demo/a%20b.txt")
	again.Header.Set("If-None-Match", first.header.Get("Etag"))
	got := set.read(set.gateway.Object(again))
	testkit.NewCheck(t).True(got.status == http.StatusNotModified)
}

func (set rig) shelve(name string, path string) {
	info, err := os.Stat(path)
	testkit.NewCheck(set.t).NoError(err)
	digest := sha256.Sum256([]byte(name))
	hashed := hex.EncodeToString(digest[:])
	record := fmt.Sprintf(`{"size":%d,"modified":%d,"etag":"\"kept\"","meta":{"x-amz-meta-color":"red","content-type":"application/x-demo","bad":"a\r\nb"}}`, info.Size(), info.ModTime().UnixNano())
	place := filepath.Join(set.folder, ".wharf", "notes", hashed[:2], hashed)
	testkit.NewCheck(set.t).NoError(os.MkdirAll(filepath.Dir(place), 0o700))
	testkit.NewCheck(set.t).NoError(os.WriteFile(place, []byte(record), 0o600))
}

func TestTheKeptDetailsOfAFileAreSent(t *testing.T) {
	set := newRig(t)
	set.shelve("sub/b.txt", filepath.Join(set.folder, "sub", "b.txt"))
	got := set.object("/demo/sub/b.txt")
	check := testkit.NewCheck(t)
	check.Equal(`"kept"`, got.header.Get("Etag"))
	check.Equal("red", got.header.Get("X-Amz-Meta-Color"))
	check.Equal("application/x-demo", got.header.Get("Content-Type"))
	check.Equal("", got.header.Get("Bad"))
	list := set.bucket("/demo?list-type=2&prefix=sub%2F")
	set.expect(list, http.StatusOK, "<ETag>&quot;kept&quot;</ETag>")
}

func TestAChangedFileLosesItsKeptDetails(t *testing.T) {
	set := newRig(t)
	set.shelve("sub/b.txt", filepath.Join(set.folder, "sub", "b.txt"))
	set.write("sub/b.txt", "longer now")
	got := set.object("/demo/sub/b.txt")
	testkit.NewCheck(t).Equal("", got.header.Get("X-Amz-Meta-Color"))
}

func TestTheAskedAnswerHeadersAreUsed(t *testing.T) {
	set := newRig(t)
	got := set.object("/demo/a%20b.txt?response-content-type=video%2Fmp4&response-content-disposition=attachment")
	check := testkit.NewCheck(t)
	check.Equal("video/mp4", got.header.Get("Content-Type"))
	check.Equal("attachment", got.header.Get("Content-Disposition"))
}

func TestAFileHasNoTags(t *testing.T) {
	set := newRig(t)
	set.expect(set.object("/demo/a%20b.txt?tagging"), http.StatusOK, "<TagSet></TagSet>")
	for _, query := range []string{"uploadId=1", "acl"} {
		set.expect(set.object("/demo/a%20b.txt?"+query), http.StatusNotImplemented, "NotImplemented")
	}
}

func TestWhatIsNotAFileIsNotFound(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.Symlink(set.config, filepath.Join(set.folder, "out")))
	for _, target := range []string{"/demo/missing", "/demo/sub", "/demo/sub/", "/demo/.DS_Store", "/demo/.wharf-trash/old.txt", "/demo/a%20b.txt/x", "/demo/out/server.json"} {
		set.expect(set.object(target), http.StatusNotFound, "<Code>NoSuchKey</Code>")
	}
}

func TestAFileThatCannotBeOpenedIsAnError(t *testing.T) {
	set := newRig(t)
	path := set.write("locked.txt", "x")
	testkit.NewCheck(t).NoError(os.Chmod(path, 0))
	set.expect(set.object("/demo/locked.txt"), http.StatusInternalServerError, "InternalError")
}

func TestAFileThatLeftIsNotFound(t *testing.T) {
	set := newRig(t)
	_, err := s3.NewObjectServer(set.folder).Serve(filepath.Join(set.folder, "gone"), set.signed(http.MethodGet, "/demo/gone"), nil)
	testkit.NewCheck(t).True(err != nil)
}

func TestNotesOfAMissingFileAndFolderAreEmpty(t *testing.T) {
	_, found := s3.NewNotes("/nowhere-at-all").Read("/nowhere-at-all/x")
	testkit.NewCheck(t).True(!found)
	testkit.NewCheck(t).True(s3.AttributeReader{}.Read("a\x00b") == nil)
}
