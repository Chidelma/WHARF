package s3

import (
	"net/http"

	"wharf/changes"
)

type ObjectWrites struct {
	visit Visit
}

func (ObjectWrites) unsupported() []string {
	return []string{"acl", "tagging", "legal-hold", "retention", "torrent", "attributes"}
}

func NewObjectWrites(visit Visit) ObjectWrites {
	return ObjectWrites{visit: visit}
}

func (writes ObjectWrites) Put(request *http.Request, key string, body string) (*http.Response, error) {
	values, err := writes.asked(request)
	if err != nil {
		return nil, err
	}
	return writes.put(request, key, body, values)
}

func (writes ObjectWrites) Post(request *http.Request, key string, body string) (*http.Response, error) {
	return writes.post(request, key, body, QueryReader{}.Values(request.URL.RawQuery))
}

func (writes ObjectWrites) Delete(request *http.Request, key string) (*http.Response, error) {
	values, err := writes.asked(request)
	if err != nil {
		return nil, err
	}
	return writes.remove(request, key, values)
}

func (writes ObjectWrites) asked(request *http.Request) (map[string]string, error) {
	values := QueryReader{}.Values(request.URL.RawQuery)
	return values, Subresources{}.Check(values, writes.unsupported())
}

func (writes ObjectWrites) put(request *http.Request, key string, body string, values map[string]string) (*http.Response, error) {
	if writes.isPart(values) {
		return NewMultipartHandler(writes.visit).Part(request, key, body)
	}
	return NewObjectPutter(writes.visit).Put(request, key, body)
}

func (ObjectWrites) isPart(values map[string]string) bool {
	_, number := values["partNumber"]
	_, upload := values["uploadId"]
	return number && upload
}

func (writes ObjectWrites) post(request *http.Request, key string, body string, values map[string]string) (*http.Response, error) {
	_, started := values["uploads"]
	_, completing := values["uploadId"]
	switch {
	case started:
		return NewMultipartHandler(writes.visit).Start(request, key)
	case completing:
		return NewMultipartHandler(writes.visit).Complete(request, key, body)
	}
	return nil, Faults{}.NotImplemented()
}

func (writes ObjectWrites) remove(request *http.Request, key string, values map[string]string) (*http.Response, error) {
	_, upload := values["uploadId"]
	if upload {
		return NewMultipartHandler(writes.visit).Abort(request, key)
	}
	return writes.delete(key)
}

func (writes ObjectWrites) delete(key string) (*http.Response, error) {
	deleter, err := writes.deleter()
	if err != nil {
		return nil, err
	}
	return Replies{}.NoContent(), deleter.Delete(key)
}

func (writes ObjectWrites) deleter() (Deleter, error) {
	err := writes.visit.Place.CheckWrites()
	if err != nil {
		return Deleter{}, err
	}
	root, err := changes.OpenDriveRoot(writes.visit.Place.Folder)
	if err != nil {
		return Deleter{}, err
	}
	return NewDeleter(root), nil
}
