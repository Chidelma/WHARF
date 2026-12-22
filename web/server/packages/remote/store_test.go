package remote_test

import (
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"wharf/remote"
	"wharf/testkit"
)

type fakeStorage struct {
	created []string
	bodies  []string
}

func (storage *fakeStorage) ServeHTTP(writer http.ResponseWriter, request *http.Request) {
	body, _ := io.ReadAll(request.Body)
	storage.bodies = append(storage.bodies, string(body))
	answers := map[string]func(){
		"HEAD /ready":     func() { writer.WriteHeader(200) },
		"HEAD /missing":   func() { writer.WriteHeader(404) },
		"HEAD /refused":   func() { writer.WriteHeader(403) },
		"PUT /missing":    func() { storage.created = append(storage.created, "missing") },
		"PUT /mine":       func() { storage.refuse(writer, 409, "BucketAlreadyOwnedByYou") },
		"PUT /taken":      func() { storage.refuse(writer, 409, "BucketAlreadyExists") },
		"GET /":           func() { storage.page(writer, request.URL.Query().Get("continuation-token")) },
		"GET /broken":     func() { writer.Write([]byte("<ListAllMyBucketsResult><Buckets>")) },
		"GET /forbidden/": func() { storage.refuse(writer, 403, "AccessDenied") },
		"HEAD /guarded":   func() { storage.guard(writer) },
	}
	answers[request.Method+" "+request.URL.Path]()
}

func (storage *fakeStorage) refuse(writer http.ResponseWriter, status int, code string) {
	writer.WriteHeader(status)
	writer.Write([]byte("<Error><Code>" + code + "</Code><Message>no</Message></Error>"))
}

func (storage *fakeStorage) guard(writer http.ResponseWriter) {
	writer.Header().Set("Content-Type", "text/plain; charset=utf-8")
	writer.WriteHeader(403)
}

func (storage *fakeStorage) page(writer http.ResponseWriter, token string) {
	pages := map[string]string{
		"":     "<ListAllMyBucketsResult><Buckets><Bucket><Name>one</Name><BucketRegion>eu-west-1</BucketRegion></Bucket></Buckets><ContinuationToken>next</ContinuationToken></ListAllMyBucketsResult>",
		"next": "<ListAllMyBucketsResult><Buckets><Bucket><Name>two</Name></Bucket></Buckets></ListAllMyBucketsResult>",
	}
	writer.Write([]byte(pages[token]))
}

func storeAt(endpoint string, bucket string, region string) remote.Store {
	return remote.NewStore(remote.Place{Endpoint: endpoint, Region: region, Bucket: bucket}, remote.AccessKey{Id: "id", Secret: "secret"})
}

func TestTheBucketStateIsReadyOrMissing(t *testing.T) {
	server := httptest.NewServer(&fakeStorage{})
	defer server.Close()
	ready, err := storeAt(server.URL, "ready", "us-east-1").BucketState()
	testkit.NewCheck(t).True(ready && err == nil)
	ready, err = storeAt(server.URL, "missing", "us-east-1").BucketState()
	testkit.NewCheck(t).True(!ready && err == nil)
	_, err = storeAt(server.URL, "refused", "us-east-1").BucketState()
	refusal := &remote.RemoteError{}
	testkit.NewCheck(t).True(errors.As(err, &refusal) && refusal.Status == 403)
}

func TestCreatingABucketSendsItsRegion(t *testing.T) {
	storage := &fakeStorage{}
	server := httptest.NewServer(storage)
	defer server.Close()
	testkit.NewCheck(t).NoError(storeAt(server.URL, "missing", "eu-west-1").CreateBucket())
	testkit.NewCheck(t).True(strings.Contains(storage.bodies[0], "<LocationConstraint>eu-west-1</LocationConstraint>"))
	testkit.NewCheck(t).NoError(storeAt(server.URL, "missing", "us-east-1").CreateBucket())
	testkit.NewCheck(t).Equal("", storage.bodies[1])
	testkit.NewCheck(t).Equal("missing missing", strings.Join(storage.created, " "))
}

func TestABucketThatIsAlreadyOursCountsAsCreated(t *testing.T) {
	server := httptest.NewServer(&fakeStorage{})
	defer server.Close()
	testkit.NewCheck(t).NoError(storeAt(server.URL, "mine", "us-east-1").CreateBucket())
	err := storeAt(server.URL, "taken", "us-east-1").CreateBucket()
	refusal := &remote.RemoteError{}
	testkit.NewCheck(t).True(errors.As(err, &refusal) && refusal.Code == "BucketAlreadyExists")
}

func TestAccountBucketsAreReadPageByPage(t *testing.T) {
	server := httptest.NewServer(&fakeStorage{})
	defer server.Close()
	found, err := storeAt(server.URL, "", "us-east-1").AccountBuckets()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("one eu-west-1 two ", found[0].Name+" "+found[0].Region+" "+found[1].Name+" "+found[1].Region)
}

func TestABadOrRefusedListIsARemoteError(t *testing.T) {
	server := httptest.NewServer(&fakeStorage{})
	defer server.Close()
	_, broken := storeAt(server.URL+"/broken", "", "us-east-1").AccountBuckets()
	_, refused := storeAt(server.URL+"/forbidden", "", "us-east-1").AccountBuckets()
	testkit.NewCheck(t).True(broken != nil)
	refusal := &remote.RemoteError{}
	testkit.NewCheck(t).True(errors.As(refused, &refusal) && refusal.Code == "AccessDenied")
}

func TestAnUnreachableEndpointIsAnUnreachableError(t *testing.T) {
	refusal := &remote.RemoteError{}
	_, err := storeAt("http://127.0.0.1:1", "ready", "us-east-1").BucketState()
	testkit.NewCheck(t).True(errors.As(err, &refusal) && refusal.Unreachable)
	err = storeAt("http://bad\x7fhost", "ready", "us-east-1").CreateBucket()
	testkit.NewCheck(t).True(errors.As(err, &refusal) && refusal.Unreachable)
}

func TestAGuardRefusalCountsAsUnreachable(t *testing.T) {
	server := httptest.NewServer(&fakeStorage{})
	defer server.Close()
	_, err := storeAt(server.URL, "guarded", "us-east-1").BucketState()
	refusal := &remote.RemoteError{}
	testkit.NewCheck(t).True(errors.As(err, &refusal) && refusal.Unreachable)
}
