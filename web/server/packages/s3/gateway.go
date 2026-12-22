package s3

import (
	"net/http"
	"time"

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

func (gateway Gateway) buckets(request *http.Request) (*http.Response, error) {
	place, err := gateway.place(request)
	if err != nil {
		return nil, err
	}
	return Replies{}.XML(http.StatusOK, NewBucketList(place).XML()), nil
}

func (gateway Gateway) bucket(request *http.Request) (*http.Response, error) {
	place, err := gateway.place(request)
	if err != nil {
		return nil, err
	}
	err = place.CheckBucket(NewTarget(request.URL.Path).Bucket)
	if err != nil {
		return nil, err
	}
	return NewBucketReader(place).Read(request)
}

func (gateway Gateway) object(request *http.Request) (*http.Response, error) {
	place, err := gateway.place(request)
	if err != nil {
		return nil, err
	}
	target := NewTarget(request.URL.Path)
	err = place.CheckBucket(target.Bucket)
	if err != nil {
		return nil, err
	}
	err = place.CheckKey(target.Key)
	if err != nil {
		return nil, err
	}
	return NewObjectReader(place).Read(request, target.Key)
}

func (gateway Gateway) place(request *http.Request) (Place, error) {
	found, err := settings.FromEnvironment()
	if err != nil {
		return Place{}, err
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
