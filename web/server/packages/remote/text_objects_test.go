package remote_test

import (
	"io"
	"net/http"
	"net/http/httptest"
	"testing"

	"wharf/remote"
	"wharf/testkit"
)

type fakeTexts struct {
	stored string
}

func (storage *fakeTexts) ServeHTTP(writer http.ResponseWriter, request *http.Request) {
	answers := map[string]func(){
		"GET /photos":          func() { writer.Write([]byte("<ListBucketResult><Contents><Key>/</Key></Contents></ListBucketResult>")) },
		"GET /empty":           func() { writer.Write([]byte("<ListBucketResult/>")) },
		"GET /photos/a":        func() { writer.Write([]byte("hello")) },
		"GET /photos/none":     func() { writer.WriteHeader(404); writer.Write([]byte("<Error><Code>NoSuchKey</Code></Error>")) },
		"GET /gone/a":          func() { writer.WriteHeader(404); writer.Write([]byte("<Error><Code>NoSuchBucket</Code></Error>")) },
		"GET /photos/locked":   func() { writer.WriteHeader(403) },
		"GET /photos/short":    func() { writer.Header().Set("Content-Length", "9"); writer.Write([]byte("he")) },
		"DELETE /photos/short": func() { writer.Header().Set("Content-Length", "9"); writer.Write([]byte("he")) },
		"PUT /photos/locked":   func() { writer.WriteHeader(403) },
		"PUT /photos/a b": func() {
			data, _ := io.ReadAll(request.Body)
			storage.stored = string(data)
		},
	}
	answers[request.Method+" "+request.URL.Path]()
}

func textsAt(t *testing.T, bucket string) (remote.Store, *fakeTexts) {
	storage := &fakeTexts{}
	server := httptest.NewServer(storage)
	t.Cleanup(server.Close)
	return storeAt(server.URL, bucket, "us-east-1"), storage
}

func TestATextObjectIsReadOrMissing(t *testing.T) {
	store, _ := textsAt(t, "photos")
	text, found, err := store.Texts().Read("a")
	testkit.NewCheck(t).True(text == "hello" && found && err == nil)
	_, found, err = store.Texts().Read("none")
	testkit.NewCheck(t).True(!found && err == nil)
}

func TestATextThatCannotBeReadIsAnError(t *testing.T) {
	store, _ := textsAt(t, "photos")
	_, _, locked := store.Texts().Read("locked")
	_, _, short := store.Texts().Read("short")
	_, _, far := storeAt("http://127.0.0.1:9", "photos", "us-east-1").Texts().Read("a")
	gone, _ := textsAt(t, "gone")
	_, _, noBucket := gone.Texts().Read("a")
	testkit.NewCheck(t).True(locked != nil && short != nil && far != nil && noBucket != nil)
}

func TestATextObjectIsWritten(t *testing.T) {
	store, storage := textsAt(t, "photos")
	testkit.NewCheck(t).NoError(store.Texts().Write("a b", "mark\n"))
	testkit.NewCheck(t).Equal("mark\n", storage.stored)
	testkit.NewCheck(t).True(store.Texts().Write("locked", "x") != nil)
	testkit.NewCheck(t).True(storeAt("http://127.0.0.1:9", "photos", "us-east-1").Texts().Write("a", "x") != nil)
}

func TestABucketKnowsWhenItIsEmpty(t *testing.T) {
	full, _ := textsAt(t, "photos")
	bare, _ := textsAt(t, "empty")
	holds, err := full.Objects().Empty()
	testkit.NewCheck(t).True(!holds && err == nil)
	none, err := bare.Objects().Empty()
	testkit.NewCheck(t).True(none && err == nil)
}
