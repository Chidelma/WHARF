package preview_test

import (
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"

	"wharf/preview"
	"wharf/problem"
	"wharf/testkit"
)

func numbersFile(t *testing.T, name string) string {
	file := filepath.Join(t.TempDir(), name)
	testkit.NewCheck(t).NoError(os.WriteFile(file, []byte("0123456789"), 0o600))
	return file
}

func bodyOf(t *testing.T, response *http.Response) string {
	data, err := io.ReadAll(response.Body)
	testkit.NewCheck(t).NoError(err)
	return string(data)
}

func TestAWholeFileIsSentWithItsHeaders(t *testing.T) {
	response, err := preview.FileAnswer{}.Of(numbersFile(t, "my note.txt"), preview.WantedFile{})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(response.StatusCode == 200 && response.ContentLength == 10)
	testkit.NewCheck(t).Equal("0123456789", bodyOf(t, response))
	testkit.NewCheck(t).Equal("text/plain", response.Header.Get("Content-Type"))
	testkit.NewCheck(t).Equal("inline; filename*=UTF-8''my%20note.txt", response.Header.Get("Content-Disposition"))
	testkit.NewCheck(t).Equal("SAMEORIGIN", response.Header.Get("X-Frame-Options"))
	testkit.NewCheck(t).True(response.Header.Get("Content-Security-Policy") != "")
}

func TestAPartOfAFileIsSent(t *testing.T) {
	response, err := preview.FileAnswer{}.Of(numbersFile(t, "a.pdf"), preview.WantedFile{Range: "bytes=2-4", Download: true})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(response.StatusCode == 206 && response.ContentLength == 3)
	testkit.NewCheck(t).Equal("234", bodyOf(t, response))
	testkit.NewCheck(t).Equal("bytes 2-4/10", response.Header.Get("Content-Range"))
	testkit.NewCheck(t).Equal("attachment; filename*=UTF-8''a.pdf", response.Header.Get("Content-Disposition"))
	testkit.NewCheck(t).Equal("frame-ancestors 'self'", response.Header.Get("Content-Security-Policy"))
}

func TestAPartOutsideTheFileIsRefused(t *testing.T) {
	response, err := preview.FileAnswer{}.Of(numbersFile(t, "a.txt"), preview.WantedFile{Range: "bytes=50-"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(response.StatusCode == 416 && response.ContentLength == -1)
	testkit.NewCheck(t).Equal("bytes */10", response.Header.Get("Content-Range"))
}

func TestAnUnchangedFileIsNotSentAgain(t *testing.T) {
	file := numbersFile(t, "a.txt")
	first, err := preview.FileAnswer{}.Of(file, preview.WantedFile{})
	testkit.NewCheck(t).NoError(err)
	again, err := preview.FileAnswer{}.Of(file, preview.WantedFile{ModifiedSince: first.Header.Get("Last-Modified")})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(again.StatusCode == 304 && again.ContentLength == 0)
	testkit.NewCheck(t).Equal("", bodyOf(t, again))
}

func TestAMissingFileCannotBeSent(t *testing.T) {
	_, err := preview.FileAnswer{}.Of(filepath.Join(t.TempDir(), "none.txt"), preview.WantedFile{})
	broken := &problem.Unreadable{}
	testkit.NewCheck(t).True(errors.As(err, &broken))
}

func TestALockedFileCannotBeSent(t *testing.T) {
	file := numbersFile(t, "a.txt")
	testkit.NewCheck(t).NoError(os.Chmod(file, 0))
	_, err := preview.FileAnswer{}.Of(file, preview.WantedFile{})
	broken := &problem.Unreadable{}
	testkit.NewCheck(t).True(errors.As(err, &broken))
}

func TestTheContentKindComesFromTheName(t *testing.T) {
	testkit.NewCheck(t).Equal("image/jpeg", preview.ContentKind{}.Of("Trip.JPG"))
	testkit.NewCheck(t).Equal("application/octet-stream", preview.ContentKind{}.Of("a.wharf-unknown"))
	testkit.NewCheck(t).Equal("application/octet-stream", preview.ContentKind{}.Of("README"))
}

func TestTheWantedFileComesFromTheRequest(t *testing.T) {
	request := httptest.NewRequest("GET", "/file?path=a&download=true", nil)
	request.Header.Set("Range", "bytes=0-1")
	wanted := preview.WantedFile{}.From(request)
	testkit.NewCheck(t).True(wanted.Download)
	testkit.NewCheck(t).Equal("bytes=0-1", wanted.Range)
}
