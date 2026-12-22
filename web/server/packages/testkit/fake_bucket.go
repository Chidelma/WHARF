package testkit

import (
	"crypto/md5"
	"encoding/hex"
	"fmt"
	"html"
	"io"
	"maps"
	"net/http"
	"net/http/httptest"
	"net/url"
	"slices"
	"strings"
	"sync"
	"testing"
)

type FakeBucket struct {
	Address string
	Refuse  map[string]int
	Before  func(action string)
	Asked   []string
	lock    sync.Mutex
	objects map[string]string
	tags    map[string]string
	parts   []string
}

func NewFakeBucket(t *testing.T) *FakeBucket {
	bucket := &FakeBucket{Refuse: map[string]int{}, Before: func(string) {}, objects: map[string]string{}, tags: map[string]string{}}
	server := httptest.NewServer(bucket)
	t.Cleanup(server.Close)
	bucket.Address = server.URL
	return bucket
}

func (bucket *FakeBucket) Put(key string, text string) {
	bucket.lock.Lock()
	defer bucket.lock.Unlock()
	bucket.store(key, text, bucket.digest(text))
}

func (bucket *FakeBucket) Remove(key string) {
	bucket.lock.Lock()
	defer bucket.lock.Unlock()
	delete(bucket.objects, key)
}

func (bucket *FakeBucket) Text(key string) string {
	bucket.lock.Lock()
	defer bucket.lock.Unlock()
	return bucket.objects[key]
}

func (bucket *FakeBucket) Keys() string {
	bucket.lock.Lock()
	defer bucket.lock.Unlock()
	return strings.Join(slices.Sorted(maps.Keys(bucket.objects)), " ")
}

func (bucket *FakeBucket) Count(action string) int {
	bucket.lock.Lock()
	defer bucket.lock.Unlock()
	return len(slices.DeleteFunc(slices.Clone(bucket.Asked), func(asked string) bool { return asked != action }))
}

func (bucket *FakeBucket) digest(text string) string {
	sum := md5.Sum([]byte(text))
	return hex.EncodeToString(sum[:])
}

func (bucket *FakeBucket) store(key string, text string, tag string) {
	bucket.objects[key] = text
	bucket.tags[key] = `"` + tag + `"`
}

func (bucket *FakeBucket) actionOf(request *http.Request, key string) string {
	query := request.URL.Query()
	switch {
	case key == "":
		return "LIST"
	case query.Has("uploads"):
		return "START"
	case query.Has("partNumber"):
		return "PART"
	case query.Has("uploadId") && request.Method == http.MethodPost:
		return "FINISH"
	case query.Has("uploadId"):
		return "ABORT"
	case request.Header.Get("X-Amz-Copy-Source") != "":
		return "COPY"
	}
	return request.Method
}

func (bucket *FakeBucket) ServeHTTP(writer http.ResponseWriter, request *http.Request) {
	_, key, _ := strings.Cut(strings.TrimPrefix(request.URL.Path, "/"), "/")
	action := bucket.actionOf(request, key)
	bucket.Before(action)
	bucket.lock.Lock()
	defer bucket.lock.Unlock()
	bucket.Asked = append(bucket.Asked, action)
	if bucket.Refuse[action] == http.StatusOK {
		fmt.Fprint(writer, "<Error><Code>InternalError</Code></Error>")
		return
	}
	if bucket.Refuse[action] != 0 {
		writer.WriteHeader(bucket.Refuse[action])
		return
	}
	body, _ := io.ReadAll(request.Body)
	bucket.answer(writer, request, key, action, string(body))
}

func (bucket *FakeBucket) answer(writer http.ResponseWriter, request *http.Request, key string, action string, body string) {
	switch action {
	case "LIST":
		bucket.list(writer, request.URL.Query().Get("continuation-token"))
	case "START":
		bucket.parts = nil
		fmt.Fprint(writer, "<InitiateMultipartUploadResult><UploadId>u1</UploadId></InitiateMultipartUploadResult>")
	case "PART":
		bucket.parts = append(bucket.parts, body)
		writer.Header().Set("ETag", `"part"`)
	case "FINISH":
		bucket.store(key, strings.Join(bucket.parts, ""), fmt.Sprintf("many-%d", len(bucket.parts)))
		fmt.Fprintf(writer, "<CompleteMultipartUploadResult><ETag>&quot;many-%d&quot;</ETag></CompleteMultipartUploadResult>", len(bucket.parts))
	case "COPY":
		source, _ := url.PathUnescape(request.Header.Get("X-Amz-Copy-Source"))
		_, from, _ := strings.Cut(strings.TrimPrefix(source, "/"), "/")
		bucket.store(key, bucket.objects[from], strings.Trim(bucket.tags[from], `"`))
		fmt.Fprint(writer, "<CopyObjectResult><ETag>x</ETag></CopyObjectResult>")
	case http.MethodPut:
		bucket.store(key, body, bucket.digest(body))
		writer.Header().Set("ETag", bucket.tags[key])
	case http.MethodDelete:
		delete(bucket.objects, key)
		writer.WriteHeader(http.StatusNoContent)
	default:
		bucket.send(writer, key)
	}
}

func (bucket *FakeBucket) send(writer http.ResponseWriter, key string) {
	text, found := bucket.objects[key]
	if !found {
		writer.WriteHeader(http.StatusNotFound)
		fmt.Fprint(writer, "<Error><Code>NoSuchKey</Code></Error>")
		return
	}
	writer.Header().Set("ETag", bucket.tags[key])
	writer.Header().Set("Content-Length", fmt.Sprint(len(text)))
	fmt.Fprint(writer, text)
}

func (bucket *FakeBucket) list(writer http.ResponseWriter, token string) {
	keys := slices.Sorted(maps.Keys(bucket.objects))
	keys = slices.DeleteFunc(keys, func(key string) bool { return key <= token })
	most := min(len(keys), 3)
	fmt.Fprint(writer, "<ListBucketResult>")
	for _, key := range keys[:most] {
		shown := map[bool]string{false: bucket.tags[key]}[strings.HasPrefix(key, "untagged")]
		fmt.Fprintf(writer, "<Contents><Key>%s</Key><Size>%d</Size><ETag>%s</ETag></Contents>", html.EscapeString(key), len(bucket.objects[key]), shown)
	}
	if most < len(keys) {
		fmt.Fprintf(writer, "<NextContinuationToken>%s</NextContinuationToken>", html.EscapeString(keys[most-1]))
	}
	fmt.Fprint(writer, "</ListBucketResult>")
}
