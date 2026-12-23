package s3

import (
	"net/http"
	"time"

	"wharf/apps"
	"wharf/caller"
	"wharf/mirrors"
	"wharf/settings"
	"wharf/volumes"
)

type Gateway struct {
	list volumes.VolumeList
	now  func() time.Time
}

func NewGateway(list volumes.VolumeList, now func() time.Time) Gateway {
	return Gateway{list: list, now: now}
}

func OpenGateway() Gateway {
	return NewGateway(volumes.SystemVolumes(), time.Now)
}

func (gateway Gateway) Buckets(request *http.Request) *http.Response {
	response, err := gateway.buckets(request)
	return gateway.answer(request.Method, response, err)
}

func (gateway Gateway) Bucket(request *http.Request) *http.Response {
	response, err := gateway.bucket(request)
	return gateway.answer(request.Method, response, err)
}

func (gateway Gateway) Object(request *http.Request) *http.Response {
	response, err := gateway.object(request)
	return gateway.answer(request.Method, response, err)
}

func (gateway Gateway) WriteBucket(request *http.Request) *http.Response {
	response, err := gateway.writeBucket(request)
	return gateway.answer(request.Method, response, err)
}

func (gateway Gateway) Put(request *http.Request, body string) *http.Response {
	response, err := gateway.write(request, func(visit Visit, key string) (*http.Response, error) {
		return NewObjectWrites(visit).Put(request, key, body)
	})
	return gateway.answer(request.Method, response, err)
}

func (gateway Gateway) Post(request *http.Request, body string) *http.Response {
	response, err := gateway.write(request, func(visit Visit, key string) (*http.Response, error) {
		return NewObjectWrites(visit).Post(request, key, body)
	})
	return gateway.answer(request.Method, response, err)
}

func (gateway Gateway) Delete(request *http.Request) *http.Response {
	response, err := gateway.write(request, func(visit Visit, key string) (*http.Response, error) {
		return NewObjectWrites(visit).Delete(request, key)
	})
	return gateway.answer(request.Method, response, err)
}

func (gateway Gateway) KeyHolder(request *http.Request) caller.Who {
	return caller.Who{Name: gateway.signer(AskedRequest{}.Of(request)).App.Name, Key: true}
}

func (gateway Gateway) signer(request *http.Request) apps.Pass {
	found, err := settings.FromEnvironment()
	if err != nil {
		return apps.Pass{}
	}
	pass, _ := NewGate(found, gateway.list, gateway.now).Signer(request)
	return pass
}

func (gateway Gateway) buckets(request *http.Request) (*http.Response, error) {
	visit, err := gateway.visit(request)
	if err != nil {
		return nil, err
	}
	return Replies{}.XML(http.StatusOK, NewBucketList(visit.Place).XML()), nil
}

func (gateway Gateway) bucket(request *http.Request) (*http.Response, error) {
	visit, err := gateway.inBucket(request)
	if err != nil {
		return nil, err
	}
	return NewBucketReader(visit.Place).Read(request)
}

func (gateway Gateway) object(request *http.Request) (*http.Response, error) {
	visit, key, err := gateway.keyed(request)
	if err != nil {
		return nil, err
	}
	return NewObjectReader(visit.Place).Read(request, key)
}

func (gateway Gateway) writeBucket(request *http.Request) (*http.Response, error) {
	visit, err := gateway.inBucket(request)
	if err != nil {
		return nil, err
	}
	response, err := NewBucketWrites(visit).Write(request)
	gateway.noted(visit.Place, err)
	return response, err
}

func (gateway Gateway) write(request *http.Request, act func(Visit, string) (*http.Response, error)) (*http.Response, error) {
	visit, key, err := gateway.keyed(request)
	if err != nil {
		return nil, err
	}
	response, err := act(visit, key)
	gateway.noted(visit.Place, err)
	return response, err
}

func (Gateway) noted(place Place, failed error) {
	if failed == nil {
		mirrors.NewPairBook(place.Settings).NoteChange(place.Folder)
	}
}

func (gateway Gateway) inBucket(request *http.Request) (Visit, error) {
	visit, err := gateway.visit(request)
	if err != nil {
		return Visit{}, err
	}
	return visit, visit.Place.CheckBucket(NewTarget(request.URL.Path).Bucket)
}

func (gateway Gateway) keyed(request *http.Request) (Visit, string, error) {
	visit, err := gateway.inBucket(request)
	if err != nil {
		return Visit{}, "", err
	}
	key := NewTarget(request.URL.Path).Key
	return visit, key, visit.Place.CheckKey(key)
}

func (gateway Gateway) visit(request *http.Request) (Visit, error) {
	found, err := settings.FromEnvironment()
	if err != nil {
		return Visit{}, err
	}
	return NewGate(found, gateway.list, gateway.now).Open(request)
}

func (gateway Gateway) answer(method string, response *http.Response, err error) *http.Response {
	answered := gateway.orFault(response, err)
	answered.Header.Set("Server", "Wharf")
	return gateway.bodiless(method, answered)
}

func (Gateway) orFault(response *http.Response, err error) *http.Response {
	if err != nil {
		return Faults{}.Of(err).Response()
	}
	return response
}

func (Gateway) bodiless(method string, response *http.Response) *http.Response {
	if method == http.MethodHead {
		response.Body = http.NoBody
	}
	return response
}
