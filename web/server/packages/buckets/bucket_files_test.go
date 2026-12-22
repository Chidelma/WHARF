package buckets_test

import (
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"

	"wharf/buckets"
	"wharf/preview"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
)

type fakeBucket struct{}

func (storage fakeBucket) ServeHTTP(writer http.ResponseWriter, request *http.Request) {
	answers := map[string]func(){
		"GET /photos": func() {
			writer.Write([]byte("<ListBucketResult><CommonPrefixes><Prefix>vaults/</Prefix></CommonPrefixes><Contents><Key>.note</Key><Size>2</Size></Contents></ListBucketResult>"))
		},
		"HEAD /photos/a.txt":     func() { writer.Header().Set("Content-Length", "5") },
		"GET /photos/a.txt":      func() { storage.read(writer, request.Header.Get("Range")) },
		"HEAD /photos/empty.txt": func() { writer.Header().Set("Content-Length", "0") },
		"HEAD /photos/gone.txt":  func() { writer.Header().Set("Content-Length", "5") },
		"GET /photos/gone.txt":   func() { writer.WriteHeader(404) },
		"HEAD /photos/short.txt": func() { writer.Header().Set("Content-Length", "5") },
		"GET /photos/short.txt":  func() { writer.Header().Set("Content-Length", "5"); writer.Write([]byte("he")) },
		"HEAD /photos/none.txt":  func() { writer.WriteHeader(404) },
		"GET /locked":            func() { writer.WriteHeader(403) },
	}
	answers[request.Method+" "+request.URL.Path]()
}

func (fakeBucket) read(writer http.ResponseWriter, wanted string) {
	answers := map[string]func(){
		"": func() { writer.Write([]byte("hello")) },
		"bytes=1-2": func() {
			writer.Header().Set("Content-Range", "bytes 1-2/5")
			writer.WriteHeader(206)
			writer.Write([]byte("el"))
		},
		"bytes=0-262143": func() { writer.WriteHeader(206); writer.Write([]byte("hello")) },
	}
	answers[wanted]()
}

func bucketFiles(t *testing.T, mirrored bool) buckets.BucketFiles {
	server := httptest.NewServer(fakeBucket{})
	t.Cleanup(server.Close)
	folder := t.TempDir()
	pairs := map[bool]string{true: `{"pairs":[{"drive":"/d","endpoint":"` + server.URL + `","bucket":"photos"}]}`, false: `{}`}[mirrored]
	os.MkdirAll(filepath.Join(folder, "server-mirrors"), 0o700)
	os.WriteFile(filepath.Join(folder, "server-mirrors", "pairs.json"), []byte(pairs), 0o600)
	connected := []settings.ConnectedBucket{
		{Id: "p", Name: "Photos", Endpoint: server.URL, Region: "us-east-1", Bucket: "photos", Profile: "lab"},
		{Id: "l", Name: "Locked", Endpoint: server.URL, Region: "us-east-1", Bucket: "locked", Profile: "lab"},
	}
	board := buckets.NewBucketBoard(settings.ServerSettings{Folder: folder, Buckets: connected}, buckets.AwsFiles{}, testPorts(server))
	return buckets.NewBucketFiles(board)
}

func TestABucketShowsItsItems(t *testing.T) {
	view, err := bucketFiles(t, false).Items("bucket-p", "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(view.Items) == 2 && !view.Truncated && !view.ReadOnly)
	testkit.NewCheck(t).Equal("vaults folder", view.Items[0].Name+" "+view.Items[0].Kind)
	testkit.NewCheck(t).Equal(".note file", view.Items[1].Name+" "+view.Items[1].Kind)
	testkit.NewCheck(t).True(view.Items[1].Hidden && view.Items[1].SizeBytes == 2)
}

func TestTheVaultsOfAMirrorBucketAreHidden(t *testing.T) {
	files := bucketFiles(t, true)
	view, err := files.Items("bucket-p", "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(view.Items) == 1)
	missing := &problem.NotFound{}
	_, itemsErr := files.Items("bucket-p", "Vaults/ada")
	_, textErr := files.Text("bucket-p", "vaults/ada/a.txt")
	_, fileErr := files.File("bucket-p", "VAULTS/ada/a.txt", preview.WantedFile{})
	testkit.NewCheck(t).True(errors.As(itemsErr, &missing) && errors.As(textErr, &missing) && errors.As(fileErr, &missing))
}

func TestARefusedBucketAnswersBadGateway(t *testing.T) {
	_, err := bucketFiles(t, false).Items("bucket-l", "")
	refused := &problem.BadGateway{}
	testkit.NewCheck(t).True(errors.As(err, &refused))
}

func TestTheTextOfABucketFile(t *testing.T) {
	files := bucketFiles(t, false)
	view, err := files.Text("bucket-p", "a.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(view.Text == "hello" && view.SizeBytes == 5 && !view.Truncated)
	view, err = files.Text("bucket-p", "empty.txt")
	testkit.NewCheck(t).True(err == nil && view.Text == "")
}

func TestATextThatCannotBeReadIsSaid(t *testing.T) {
	files := bucketFiles(t, false)
	_, noPath := files.Text("bucket-p", "")
	testkit.NewCheck(t).Equal("this is not a file", noPath.Error())
	_, none := files.Text("bucket-p", "none.txt")
	testkit.NewCheck(t).Equal("this folder does not exist", none.Error())
	refused := &problem.BadGateway{}
	_, gone := files.Text("bucket-p", "gone.txt")
	testkit.NewCheck(t).True(errors.As(gone, &refused))
	broken := &problem.Unreadable{}
	_, short := files.Text("bucket-p", "short.txt")
	testkit.NewCheck(t).True(errors.As(short, &broken))
}

func TestABucketFileIsSentWholeOrInPart(t *testing.T) {
	files := bucketFiles(t, false)
	whole, err := files.File("bucket-p", "a.txt", preview.WantedFile{Download: true})
	testkit.NewCheck(t).NoError(err)
	data, _ := io.ReadAll(whole.Body)
	testkit.NewCheck(t).True(whole.StatusCode == 200 && string(data) == "hello")
	testkit.NewCheck(t).Equal("attachment; filename*=UTF-8''a.txt", whole.Header.Get("Content-Disposition"))
	part, err := files.File("bucket-p", "a.txt", preview.WantedFile{Range: "bytes=1-2"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(part.StatusCode == 206 && part.ContentLength == 2)
	testkit.NewCheck(t).Equal("bytes 1-2/5", part.Header.Get("Content-Range"))
	refused := &problem.BadGateway{}
	_, gone := files.File("bucket-p", "gone.txt", preview.WantedFile{})
	testkit.NewCheck(t).True(errors.As(gone, &refused))
}

func TestOnlyBucketPlacesBelongToTheBuckets(t *testing.T) {
	files := bucketFiles(t, false)
	testkit.NewCheck(t).True(files.Owns("bucket-p") && !files.Owns("0123456789abcdef"))
}

func TestAnUnknownBucketHasNoFiles(t *testing.T) {
	files := bucketFiles(t, false)
	missing := &problem.NotFound{}
	_, itemsErr := files.Items("bucket-zz", "")
	_, fileErr := files.File("bucket-zz", "a.txt", preview.WantedFile{})
	testkit.NewCheck(t).True(errors.As(itemsErr, &missing) && errors.As(fileErr, &missing))
}
