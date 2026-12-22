package remote

import (
	"encoding/xml"
	"io"
	"net/http"
	"net/url"
)

type TextObjects struct {
	objects ObjectStore
}

func (store Store) Texts() TextObjects {
	return TextObjects{objects: store.Objects()}
}

func (TextObjects) sending() string {
	return "store an object"
}

func (TextObjects) missingCode() string {
	return "NoSuchKey"
}

func (texts TextObjects) Read(key string) (string, bool, error) {
	response, err := texts.objects.ask(http.MethodGet, key, "", texts.objects.reading())
	if err != nil {
		return "", false, err
	}
	defer response.Body.Close()
	body, err := io.ReadAll(io.LimitReader(response.Body, texts.objects.store.bodyLimit()))
	if err != nil {
		return "", false, texts.objects.store.unreachable(texts.objects.reading(), err)
	}
	return texts.textOf(answer{status: response.StatusCode, kind: response.Header.Get("Content-Type"), body: body})
}

func (texts TextObjects) textOf(reply answer) (string, bool, error) {
	switch reply.status {
	case http.StatusOK:
		return string(reply.body), true, nil
	case http.StatusNotFound:
		return texts.missing(reply)
	}
	return "", false, texts.objects.store.refusal(reply, texts.objects.reading())
}

func (texts TextObjects) missing(reply answer) (string, bool, error) {
	found := serviceError{}
	_ = xml.Unmarshal(reply.body, &found)
	if found.Code != texts.missingCode() {
		return "", false, texts.objects.store.refusal(reply, texts.objects.reading())
	}
	return "", false, nil
}

func (texts TextObjects) Write(key string, text string) error {
	store := texts.objects.store
	reply, err := store.send(http.MethodPut, store.bucketPath()+"/"+key, url.Values{}, []byte(text), texts.sending())
	if err != nil {
		return err
	}
	return texts.sent(reply)
}

func (texts TextObjects) sent(reply answer) error {
	if reply.status != http.StatusOK {
		return texts.objects.store.refusal(reply, texts.sending())
	}
	return nil
}
