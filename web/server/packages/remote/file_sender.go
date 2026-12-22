package remote

import (
	"context"
	"io"
	"net/http"
	"time"
)

type fileSender struct {
	store   Store
	context context.Context
	pause   func(time.Duration)
}

func (fileSender) mostTries() int {
	return 3
}

func (fileSender) stallLimit() time.Duration {
	return 5 * time.Minute
}

func (sender fileSender) send(call fileCall) (fileAnswer, error) {
	hash, err := call.part.hash()
	if err != nil {
		return fileAnswer{}, err
	}
	reply, err := sender.try(call, hash)
	for tries := 1; tries < sender.mostTries() && sender.worthAnother(reply, err); tries++ {
		sender.pause(time.Duration(tries) * time.Second)
		reply, err = sender.try(call, hash)
	}
	return reply, err
}

func (sender fileSender) worthAnother(reply fileAnswer, err error) bool {
	busy := reply.status >= http.StatusInternalServerError || reply.status == http.StatusTooManyRequests
	return sender.context.Err() == nil && (err != nil || busy)
}

func (sender fileSender) try(call fileCall, hash string) (fileAnswer, error) {
	waiting, stop := context.WithCancel(sender.context)
	defer stop()
	timer := time.AfterFunc(sender.stallLimit(), stop)
	defer timer.Stop()
	request, err := http.NewRequestWithContext(waiting, call.method, sender.store.address(sender.store.bucketPath()+"/"+call.key), nil)
	if err != nil {
		return fileAnswer{}, sender.store.unreachable(call.action, err)
	}
	sender.fill(request, call, timer)
	sender.store.signer.SignHash(request, hash)
	return sender.answered(request, call.action)
}

func (sender fileSender) fill(request *http.Request, call fileCall, timer *time.Timer) {
	request.URL.RawQuery = call.query.Encode()
	request.ContentLength = call.part.length
	sender.setBody(request, stallReader{source: call.part.reader(), timer: timer, limit: sender.stallLimit()})
	sender.setSource(request, call.source)
}

func (fileSender) setBody(request *http.Request, body io.Reader) {
	if request.ContentLength > 0 {
		request.Body = io.NopCloser(body)
	}
}

func (sender fileSender) setSource(request *http.Request, source string) {
	if source != "" {
		request.Header.Set("X-Amz-Copy-Source", sender.store.signer.escapedPath(sender.store.bucketPath()+"/"+source))
	}
}

func (sender fileSender) answered(request *http.Request, action string) (fileAnswer, error) {
	response, err := (&http.Client{Transport: http.DefaultTransport}).Do(request)
	if err != nil {
		return fileAnswer{}, sender.store.unreachable(action, err)
	}
	defer response.Body.Close()
	body, err := io.ReadAll(io.LimitReader(response.Body, sender.store.bodyLimit()))
	if err != nil {
		return fileAnswer{}, sender.store.unreachable(action, err)
	}
	reply := answer{status: response.StatusCode, kind: response.Header.Get("Content-Type"), body: body}
	return fileAnswer{answer: reply, tag: response.Header.Get("ETag"), length: response.ContentLength}, nil
}
