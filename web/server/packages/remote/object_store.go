package remote

import (
	"context"
	"encoding/xml"
	"io"
	"net/http"
	"net/url"
	"strings"
	"time"
)

type ObjectStore struct {
	store Store
}

func (store Store) Objects() ObjectStore {
	return ObjectStore{store: store}
}

func (ObjectStore) listing() string {
	return "list the bucket"
}

func (ObjectStore) describing() string {
	return "describe an object"
}

func (ObjectStore) reading() string {
	return "read an object"
}

func (objects ObjectStore) Folder(path string, most int) (ObjectFolder, error) {
	return objects.allPages(objects.prefixOf(path), most)
}

func (ObjectStore) prefixOf(path string) string {
	if path == "" {
		return ""
	}
	return strings.TrimRight(path, "/") + "/"
}

func (objects ObjectStore) allPages(prefix string, most int) (ObjectFolder, error) {
	entries := []ObjectEntry{}
	page := objectPage{}
	var err error
	for first := true; err == nil && len(entries) < most && (first || page.Next != ""); first = false {
		page, err = objects.page(prefix, page.Next)
		entries = append(entries, objects.entriesOf(page, prefix)...)
	}
	return ObjectFolder{Entries: entries[:min(len(entries), most)], Truncated: page.Next != ""}, err
}

func (objects ObjectStore) page(prefix string, next string) (objectPage, error) {
	query := url.Values{"list-type": {"2"}, "delimiter": {"/"}, "prefix": {prefix}}
	objects.store.addToken(query, next)
	return objects.asked(query)
}

func (objects ObjectStore) fullPage(next string) (objectPage, error) {
	query := url.Values{"list-type": {"2"}}
	objects.store.addToken(query, next)
	return objects.asked(query)
}

func (objects ObjectStore) Empty() (bool, error) {
	page, err := objects.asked(url.Values{"list-type": {"2"}, "max-keys": {"1"}})
	return len(page.Objects) == 0, err
}

func (objects ObjectStore) asked(query url.Values) (objectPage, error) {
	reply, err := objects.store.send(http.MethodGet, objects.store.bucketPath(), query, nil, objects.listing())
	if err != nil {
		return objectPage{}, err
	}
	return objects.parsedPage(reply)
}

func (objects ObjectStore) parsedPage(reply answer) (objectPage, error) {
	page := objectPage{}
	if reply.status != http.StatusOK || xml.Unmarshal(reply.body, &page) != nil {
		return page, objects.store.refusal(reply, objects.listing())
	}
	return page, nil
}

func (objects ObjectStore) entriesOf(page objectPage, prefix string) []ObjectEntry {
	return append(objects.foldersOf(page.Folders, prefix), objects.filesOf(page.Objects, prefix)...)
}

func (objects ObjectStore) foldersOf(prefixes []string, prefix string) []ObjectEntry {
	entries := []ObjectEntry{}
	for _, folder := range prefixes {
		name := strings.TrimRight(strings.TrimPrefix(folder, prefix), "/")
		entries = objects.added(entries, ObjectEntry{Name: name, Folder: true})
	}
	return entries
}

func (objects ObjectStore) filesOf(listed []listedObject, prefix string) []ObjectEntry {
	entries := []ObjectEntry{}
	for _, object := range listed {
		name := strings.TrimPrefix(object.Key, prefix)
		entries = objects.added(entries, ObjectEntry{Name: name, Size: uint64(max(object.Size, 0)), Modified: objects.secondsOf(object.LastModified)})
	}
	return entries
}

func (ObjectStore) added(entries []ObjectEntry, entry ObjectEntry) []ObjectEntry {
	if entry.Name == "" {
		return entries
	}
	return append(entries, entry)
}

func (ObjectStore) secondsOf(text string) *int64 {
	moment, err := time.Parse(time.RFC3339, text)
	if err != nil {
		return nil
	}
	seconds := max(moment.Unix(), 0)
	return &seconds
}

func (objects ObjectStore) Size(key string) (uint64, bool, error) {
	response, err := objects.ask(http.MethodHead, key, "", objects.describing())
	if err != nil {
		return 0, false, err
	}
	defer response.Body.Close()
	return objects.sizeOf(response)
}

func (objects ObjectStore) sizeOf(response *http.Response) (uint64, bool, error) {
	switch response.StatusCode {
	case http.StatusOK:
		return uint64(max(response.ContentLength, 0)), true, nil
	case http.StatusNotFound:
		return 0, false, nil
	}
	return 0, false, objects.refused(response, objects.describing())
}

func (objects ObjectStore) Open(key string, wanted string) (OpenObject, error) {
	response, err := objects.ask(http.MethodGet, key, wanted, objects.reading())
	if err != nil {
		return OpenObject{}, err
	}
	return objects.opened(response)
}

func (objects ObjectStore) opened(response *http.Response) (OpenObject, error) {
	if response.StatusCode != http.StatusOK && response.StatusCode != http.StatusPartialContent {
		defer response.Body.Close()
		return OpenObject{}, objects.refused(response, objects.reading())
	}
	return OpenObject{Length: response.ContentLength, Range: response.Header.Get("Content-Range"), Body: response.Body}, nil
}

func (objects ObjectStore) refused(response *http.Response, action string) error {
	body, _ := io.ReadAll(io.LimitReader(response.Body, objects.store.bodyLimit()))
	return objects.store.refusal(answer{status: response.StatusCode, kind: response.Header.Get("Content-Type"), body: body}, action)
}

func (objects ObjectStore) ask(method string, key string, wanted string, action string) (*http.Response, error) {
	waiting, stop := context.WithCancel(context.Background())
	request, err := http.NewRequestWithContext(waiting, method, objects.store.address(objects.store.bucketPath()+"/"+key), nil)
	if err != nil {
		stop()
		return nil, objects.store.unreachable(action, err)
	}
	request.Header.Set("Accept-Encoding", "identity")
	objects.setRange(request, wanted)
	objects.store.signer.Sign(request, nil)
	return objects.sent(request, stop, action)
}

func (ObjectStore) setRange(request *http.Request, wanted string) {
	if wanted != "" {
		request.Header.Set("Range", wanted)
	}
}

func (objects ObjectStore) sent(request *http.Request, stop context.CancelFunc, action string) (*http.Response, error) {
	timer := time.AfterFunc(objects.store.waitLimit(), stop)
	defer timer.Stop()
	response, err := (&http.Client{Transport: http.DefaultTransport}).Do(request)
	if err != nil {
		return nil, objects.store.unreachable(action, err)
	}
	return response, nil
}
