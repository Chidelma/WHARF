package s3

import (
	"io"
	"net/http"
	"os"
	"time"

	"wharf/changes"
)

type MultipartHandler struct {
	visit Visit
}

func (MultipartHandler) uploadID() string {
	return "uploadId"
}

func NewMultipartHandler(visit Visit) MultipartHandler {
	return MultipartHandler{visit: visit}
}

func (handler MultipartHandler) Start(request *http.Request, key string) (*http.Response, error) {
	store, meta, err := handler.starting(request, key)
	if err != nil {
		return nil, err
	}
	now := time.Now()
	_ = store.DropOld(now)
	id, err := store.Create(UploadInfo{Key: key, Meta: meta, Started: now.Unix()})
	if err != nil {
		return nil, err
	}
	fields := []QueryPair{{Name: "Bucket", Value: handler.visit.Place.Bucket}, {Name: "Key", Value: key}, {Name: "UploadId", Value: id}}
	return Replies{}.Fields("InitiateMultipartUploadResult", fields), nil
}

func (handler MultipartHandler) Part(request *http.Request, key string, body string) (*http.Response, error) {
	store, number, err := handler.part(request, key)
	if err != nil {
		return nil, err
	}
	if (CopySource{}).Present(request.Header) {
		return handler.copyPart(request, store, number)
	}
	return handler.sendPart(request, store, number, body)
}

func (handler MultipartHandler) Complete(request *http.Request, key string, body string) (*http.Response, error) {
	store, id, err := handler.upload(request, key)
	if err != nil {
		return nil, err
	}
	record, err := handler.completed(request, store, id, body)
	if err != nil {
		return nil, err
	}
	bucket := handler.visit.Place.Bucket
	fields := []QueryPair{{Name: "Location", Value: "/" + bucket + "/" + key}, {Name: "Bucket", Value: bucket}, {Name: "Key", Value: key}, {Name: "ETag", Value: record.ETag}}
	return Replies{}.Fields("CompleteMultipartUploadResult", fields), nil
}

func (handler MultipartHandler) Abort(request *http.Request, key string) (*http.Response, error) {
	store, id, err := handler.upload(request, key)
	if err != nil {
		return nil, err
	}
	return Replies{}.NoContent(), store.Abort(id)
}

func (handler MultipartHandler) store() (MultipartStore, error) {
	root, err := changes.OpenDriveRoot(handler.visit.Place.Folder)
	if err != nil {
		return MultipartStore{}, err
	}
	return NewMultipartStore(root.Real()), nil
}

func (handler MultipartHandler) starting(request *http.Request, key string) (MultipartStore, map[string]string, error) {
	err := handler.visit.Place.CheckWrites()
	if err != nil {
		return MultipartStore{}, nil, err
	}
	_, err = ParseKeyPath(key)
	if err != nil {
		return MultipartStore{}, nil, err
	}
	meta, err := Meta{}.From(request.Header)
	if err != nil {
		return MultipartStore{}, nil, err
	}
	store, err := handler.store()
	return store, meta, err
}

func (handler MultipartHandler) upload(request *http.Request, key string) (MultipartStore, string, error) {
	err := handler.visit.Place.CheckWrites()
	if err != nil {
		return MultipartStore{}, "", err
	}
	store, err := handler.store()
	if err != nil {
		return MultipartStore{}, "", err
	}
	id := QueryReader{}.Values(request.URL.RawQuery)[handler.uploadID()]
	return store, id, handler.owned(store, id, key)
}

func (handler MultipartHandler) owned(store MultipartStore, id string, key string) error {
	info, err := store.Info(id)
	if err != nil {
		return err
	}
	return Verdict{}.Refuse(info.Key != key, Faults{}.NoSuchUpload())
}

func (handler MultipartHandler) part(request *http.Request, key string) (MultipartStore, int, error) {
	number, err := MultipartStore{}.PartNumber(QueryReader{}.Values(request.URL.RawQuery)["partNumber"])
	if err != nil {
		return MultipartStore{}, 0, err
	}
	store, _, err := handler.upload(request, key)
	return store, number, err
}

func (handler MultipartHandler) sendPart(request *http.Request, store MultipartStore, number int, body string) (*http.Response, error) {
	details, err := ReadPutDetails(request.Header)
	if err != nil {
		return nil, err
	}
	err = NewRoom(handler.visit.Place).CheckLength(details)
	if err != nil {
		return nil, err
	}
	file, err := os.Open(body)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	source := BodyOpener{}.Open(file, details, handler.visit.Proof)
	etag, err := handler.saved(request, store, PartSource{Number: number, Source: source, Bytes: details.Length, Details: details})
	if err != nil {
		return nil, err
	}
	return Replies{}.WithETag(etag), nil
}

func (handler MultipartHandler) copyPart(request *http.Request, store MultipartStore, number int) (*http.Response, error) {
	name, err := NewObjectPutter(handler.visit).Source(request.Header)
	if err != nil {
		return nil, err
	}
	file, size, err := SourceFile{}.Open(name)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	span, err := CopyRange{}.Read(request.Header, size)
	if err != nil {
		return nil, err
	}
	source := io.NewSectionReader(file, span.First, span.Length())
	etag, err := handler.saved(request, store, PartSource{Number: number, Source: source, Bytes: span.Length()})
	if err != nil {
		return nil, err
	}
	return Replies{}.Copied("CopyPartResult", etag, time.Now()), nil
}

func (handler MultipartHandler) saved(request *http.Request, store MultipartStore, part PartSource) (string, error) {
	id := QueryReader{}.Values(request.URL.RawQuery)[handler.uploadID()]
	beside, err := store.SizeBeside(id, part.Number)
	if err != nil {
		return "", err
	}
	room := NewRoom(handler.visit.Place)
	err = room.CheckFile(beside + part.Bytes)
	if err != nil {
		return "", err
	}
	hold, err := room.Hold(part.Bytes)
	if err != nil {
		return "", err
	}
	etag, err := store.SavePart(id, part.Number, part.Source, part.Details)
	hold.Release(err == nil)
	return etag, err
}

func (handler MultipartHandler) completed(request *http.Request, store MultipartStore, id string, body string) (NoteRecord, error) {
	parts, err := handler.wanted(request, body)
	if err != nil {
		return NoteRecord{}, err
	}
	size, err := store.SizeBeside(id, 0)
	if err != nil {
		return NoteRecord{}, err
	}
	err = NewRoom(handler.visit.Place).CheckFile(size)
	if err != nil {
		return NoteRecord{}, err
	}
	return store.Complete(id, parts)
}

func (handler MultipartHandler) wanted(request *http.Request, body string) ([]CompletePart, error) {
	file, err := os.Open(body)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	text, err := XMLBody{}.Read(file, request.Header, handler.visit.Proof)
	if err != nil {
		return nil, err
	}
	parsed, err := CompleteRequest{}.Parse(text)
	return parsed.Parts, err
}
