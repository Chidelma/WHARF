package s3

import (
	"net/http"
)

type BucketWrites struct {
	visit Visit
}

func NewBucketWrites(visit Visit) BucketWrites {
	return BucketWrites{visit: visit}
}

func (writes BucketWrites) Write(request *http.Request) (*http.Response, error) {
	return writes.choose(request, QueryReader{}.Values(request.URL.RawQuery))
}

func (writes BucketWrites) choose(request *http.Request, values map[string]string) (*http.Response, error) {
	_, deleting := values["delete"]
	switch {
	case request.Method == http.MethodPut:
		return nil, Faults{}.BucketAlreadyOwnedByYou()
	case request.Method == http.MethodPost && deleting:
		return writes.deleteMany(request)
	}
	return nil, Faults{}.NotImplemented()
}

func (writes BucketWrites) deleteMany(request *http.Request) (*http.Response, error) {
	deleter, err := NewObjectWrites(writes.visit).deleter()
	if err != nil {
		return nil, err
	}
	wanted, err := writes.wanted(request)
	if err != nil {
		return nil, err
	}
	return Replies{}.XML(http.StatusOK, DeleteAnswer{}.XML(writes.deleted(deleter, wanted.Objects), wanted.Quiet)), nil
}

func (writes BucketWrites) wanted(request *http.Request) (DeleteRequest, error) {
	text, err := XMLBody{}.Read(request.Body, request.Header, writes.visit.Proof)
	if err != nil {
		return DeleteRequest{}, err
	}
	return DeleteRequest{}.Parse(text)
}

func (writes BucketWrites) deleted(deleter Deleter, targets []DeleteTarget) []DeleteResult {
	results := []DeleteResult{}
	for _, target := range targets {
		results = append(results, DeleteResult{Key: target.Key, Failure: writes.deleteOne(deleter, target.Key)})
	}
	return results
}

func (writes BucketWrites) deleteOne(deleter Deleter, key string) error {
	err := writes.visit.Place.CheckKey(key)
	if err != nil {
		return err
	}
	return deleter.Delete(key)
}
