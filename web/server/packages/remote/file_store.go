package remote

import (
	"context"
	"encoding/xml"
	"net/http"
	"net/url"
	"os"
	"strconv"
	"time"
)

type FileStore struct {
	sender  fileSender
	largest int64
	plan    partPlan
}

func (store Store) Files(waiting context.Context) FileStore {
	sender := fileSender{store: store, context: waiting, pause: time.Sleep}
	return FileStore{sender: sender, largest: FileStore{}.usualLargest(), plan: partPlan{smallest: FileStore{}.usualPart()}}
}

func (FileStore) usualLargest() int64 {
	return 64 << 20
}

func (FileStore) usualPart() int64 {
	return 16 << 20
}

func (files FileStore) WithSizes(largest int64, part int64) FileStore {
	return FileStore{sender: files.sender, largest: largest, plan: partPlan{smallest: part}}
}

func (files FileStore) WithPause(pause func(time.Duration)) FileStore {
	files.sender.pause = pause
	return files
}

func (FileStore) storing() string {
	return "store an object"
}

func (FileStore) starting() string {
	return "start a multipart upload"
}

func (FileStore) finishing() string {
	return "finish a multipart upload"
}

func (files FileStore) List() (map[string]StoredObject, error) {
	objects := files.sender.store.Objects()
	found := map[string]StoredObject{}
	page := objectPage{}
	var err error
	for first := true; err == nil && files.sender.context.Err() == nil && (first || page.Next != ""); first = false {
		page, err = objects.fullPage(page.Next)
		files.add(found, page.Objects)
	}
	return files.tagged(found, files.firstOf(err, files.sender.context.Err()))
}

func (FileStore) add(found map[string]StoredObject, listed []listedObject) {
	for _, object := range listed {
		found[object.Key] = StoredObject{}.Of(object.Size, object.Tag)
	}
}

func (files FileStore) tagged(found map[string]StoredObject, err error) (map[string]StoredObject, error) {
	for _, key := range files.untagged(found) {
		err = files.firstOf(err, files.describe(found, key))
	}
	return found, err
}

func (FileStore) untagged(found map[string]StoredObject) []string {
	keys := []string{}
	for key, object := range found {
		keys = append(keys, map[bool][]string{true: {key}}[object.Tag == ""]...)
	}
	return keys
}

func (files FileStore) describe(found map[string]StoredObject, key string) error {
	object, present, err := files.Head(key)
	found[key] = object
	if !present {
		delete(found, key)
	}
	return err
}

func (FileStore) firstOf(first error, second error) error {
	if first != nil {
		return first
	}
	return second
}

func (files FileStore) Head(key string) (StoredObject, bool, error) {
	action := "describe an object"
	reply, err := files.sender.send(fileCall{method: http.MethodHead, key: key, part: filePart{}.ofBytes(nil), action: action})
	if err != nil {
		return StoredObject{}, false, err
	}
	present, err := files.sender.store.readyOf(reply.answer, action)
	return files.described(reply, present), present, err
}

func (FileStore) described(reply fileAnswer, present bool) StoredObject {
	if !present {
		return StoredObject{}
	}
	return StoredObject{}.Of(reply.length, reply.tag)
}

func (files FileStore) Delete(key string) error {
	_, err := files.done(fileCall{method: http.MethodDelete, key: key, part: filePart{}.ofBytes(nil), action: "delete an object"})
	return err
}

func (files FileStore) Copy(from string, to string) error {
	_, err := files.done(fileCall{method: http.MethodPut, key: to, source: from, part: filePart{}.ofBytes(nil), action: "copy an object"})
	return err
}

func (files FileStore) Upload(key string, path string) (StoredObject, error) {
	about, err := os.Stat(path)
	if err != nil {
		return StoredObject{}, err
	}
	file, err := os.Open(path)
	if err != nil {
		return StoredObject{}, err
	}
	defer file.Close()
	return files.sent(key, filePart{source: file, length: about.Size()})
}

func (files FileStore) sent(key string, whole filePart) (StoredObject, error) {
	if whole.length > files.largest {
		return files.inParts(key, whole)
	}
	reply, err := files.done(fileCall{method: http.MethodPut, key: key, part: whole, action: files.storing()})
	return StoredObject{}.Of(whole.length, reply.tag), err
}

func (files FileStore) inParts(key string, whole filePart) (StoredObject, error) {
	started := startedUpload{}
	err := files.read(&started, fileCall{method: http.MethodPost, key: key, query: url.Values{"uploads": {""}}, part: filePart{}.ofBytes(nil), action: files.starting()})
	if err != nil {
		return StoredObject{}, err
	}
	tag, err := files.partsAndFinish(key, started.Id, whole)
	files.stopAfter(err, key, started.Id)
	return StoredObject{}.Of(whole.length, tag), err
}

func (files FileStore) partsAndFinish(key string, upload string, whole filePart) (string, error) {
	finished := finishedParts{}
	for index, part := range files.plan.parts(whole.source, whole.length) {
		reply, err := files.done(fileCall{method: http.MethodPut, key: key, query: url.Values{"partNumber": {strconv.Itoa(index + 1)}, "uploadId": {upload}}, part: part, action: "store an upload part"})
		if err != nil {
			return "", err
		}
		finished.Parts = append(finished.Parts, finishedPart{Number: index + 1, Tag: reply.tag})
	}
	return files.finish(key, upload, finished)
}

func (files FileStore) finish(key string, upload string, finished finishedParts) (string, error) {
	text, _ := xml.Marshal(finished)
	result := finishedUpload{}
	err := files.read(&result, fileCall{method: http.MethodPost, key: key, query: url.Values{"uploadId": {upload}}, part: filePart{}.ofBytes(text), action: files.finishing()})
	return result.Tag, err
}

func (files FileStore) stopAfter(failure error, key string, upload string) {
	if failure == nil {
		return
	}
	lasting := files.sender
	lasting.context = context.WithoutCancel(files.sender.context)
	_, _ = lasting.send(fileCall{method: http.MethodDelete, key: key, query: url.Values{"uploadId": {upload}}, part: filePart{}.ofBytes(nil), action: "stop a multipart upload"})
}

func (files FileStore) read(target any, call fileCall) error {
	reply, err := files.done(call)
	if err != nil {
		return err
	}
	if xml.Unmarshal(reply.body, target) != nil {
		return files.sender.store.refusal(reply.answer, call.action)
	}
	return nil
}

func (files FileStore) done(call fileCall) (fileAnswer, error) {
	reply, err := files.sender.send(call)
	if err != nil {
		return reply, err
	}
	if !files.succeeded(reply) {
		return reply, files.sender.store.refusal(reply.answer, call.action)
	}
	return reply, nil
}

func (FileStore) succeeded(reply fileAnswer) bool {
	return reply.status/100 == 2 && !reply.hiddenError()
}
