package remote

import (
	"context"
	"errors"
	"io"
	"io/fs"
	"net/http"
	"os"
	"time"
)

type fileDownload struct {
	sender fileSender
	key    string
	target string
}

func (files FileStore) Download(key string, target string) (StoredObject, error) {
	return fileDownload{sender: files.sender, key: key, target: target}.run()
}

func (fileDownload) action() string {
	return "read an object"
}

func (download fileDownload) run() (StoredObject, error) {
	object, err := download.try()
	for tries := 1; tries < download.sender.mostTries() && download.worthAnother(err); tries++ {
		download.sender.pause(time.Duration(tries) * time.Second)
		object, err = download.try()
	}
	return object, err
}

func (download fileDownload) worthAnother(err error) bool {
	var refused *RemoteError
	remote := errors.As(err, &refused) && (refused.Unreachable || refused.Status >= http.StatusInternalServerError || refused.Status == http.StatusTooManyRequests)
	return remote && download.sender.context.Err() == nil
}

func (download fileDownload) try() (StoredObject, error) {
	waiting, stop := context.WithCancel(download.sender.context)
	defer stop()
	timer := time.AfterFunc(download.sender.stallLimit(), stop)
	defer timer.Stop()
	response, err := download.asked(waiting)
	if err != nil {
		return StoredObject{}, download.sender.store.unreachable(download.action(), err)
	}
	defer response.Body.Close()
	if response.StatusCode != http.StatusOK {
		return StoredObject{}, download.refused(response)
	}
	return download.saved(response, stallReader{source: response.Body, timer: timer, limit: download.sender.stallLimit()})
}

func (download fileDownload) asked(waiting context.Context) (*http.Response, error) {
	call := fileCall{method: http.MethodGet, key: download.key, part: filePart{}.ofBytes(nil), action: download.action()}
	hash, _ := call.part.hash()
	request, err := http.NewRequestWithContext(waiting, call.method, download.sender.store.address(download.sender.store.bucketPath()+"/"+call.key), nil)
	if err != nil {
		return nil, err
	}
	request.Header.Set("Accept-Encoding", "identity")
	download.sender.store.signer.SignHash(request, hash)
	return (&http.Client{Transport: http.DefaultTransport}).Do(request)
}

func (download fileDownload) refused(response *http.Response) error {
	body, _ := io.ReadAll(io.LimitReader(response.Body, download.sender.store.bodyLimit()))
	return download.sender.store.refusal(answer{status: response.StatusCode, kind: response.Header.Get("Content-Type"), body: body}, download.action())
}

func (download fileDownload) saved(response *http.Response, body io.Reader) (StoredObject, error) {
	file, err := os.Create(download.target)
	if err != nil {
		return StoredObject{}, err
	}
	defer file.Close()
	written, err := io.Copy(file, body)
	err = errors.Join(download.named(err), file.Close())
	return StoredObject{}.Of(written, response.Header.Get("ETag")), err
}

func (download fileDownload) named(err error) error {
	var local *fs.PathError
	if err == nil || errors.As(err, &local) {
		return err
	}
	return download.sender.store.unreachable(download.action(), err)
}
