package remote

import (
	"bytes"
	"encoding/xml"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"slices"
	"strings"
	"time"
)

type Store struct {
	place  Place
	signer Signer
	client *http.Client
}

func NewStore(place Place, key AccessKey) Store {
	client := &http.Client{Transport: http.DefaultTransport, Timeout: Store{}.waitLimit()}
	return Store{place: place, signer: NewSigner(key, place.Region), client: client}
}

func (Store) waitLimit() time.Duration {
	return 30 * time.Second
}

func (Store) bodyLimit() int64 {
	return 8 << 20
}

func (Store) regionsWithoutLocation() []string {
	return []string{"us-east-1", "auto"}
}

func (Store) ownedCode() string {
	return "BucketAlreadyOwnedByYou"
}

func (store Store) BucketState() (bool, error) {
	reply, err := store.send(http.MethodHead, store.bucketPath(), url.Values{}, nil, "check the bucket")
	if err != nil {
		return false, err
	}
	return store.readyOf(reply, "check the bucket")
}

func (store Store) CreateBucket() error {
	reply, err := store.send(http.MethodPut, store.bucketPath(), url.Values{}, store.bucketSettings(), "create the bucket")
	if err != nil {
		return err
	}
	return store.createdOf(reply)
}

func (store Store) AccountBuckets() ([]AccountBucket, error) {
	return store.allPages()
}

func (store Store) allPages() ([]AccountBucket, error) {
	found := []AccountBucket{}
	page := accountPage{}
	var err error
	for first := true; err == nil && (first || page.Next != ""); first = false {
		next := page.Next
		page = accountPage{}
		err = store.readPage(&page, next)
		found = append(found, page.Buckets...)
	}
	return found, err
}

func (store Store) readPage(page *accountPage, next string) error {
	query := url.Values{"max-buckets": {"1000"}}
	store.addToken(query, next)
	reply, err := store.send(http.MethodGet, "/", query, nil, "list the buckets")
	if err != nil {
		return err
	}
	return store.parsedPage(reply, page)
}

func (Store) addToken(query url.Values, next string) {
	if next != "" {
		query.Set("continuation-token", next)
	}
}

func (store Store) parsedPage(reply answer, page *accountPage) error {
	if reply.status != http.StatusOK || xml.Unmarshal(reply.body, page) != nil {
		return store.refusal(reply, "list the buckets")
	}
	return nil
}

func (store Store) bucketPath() string {
	return "/" + store.place.Bucket
}

func (store Store) bucketSettings() []byte {
	if slices.Contains(store.regionsWithoutLocation(), store.place.Region) {
		return nil
	}
	return []byte(`<CreateBucketConfiguration xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><LocationConstraint>` + store.place.Region + `</LocationConstraint></CreateBucketConfiguration>`)
}

func (store Store) readyOf(reply answer, action string) (bool, error) {
	switch reply.status {
	case http.StatusOK:
		return true, nil
	case http.StatusNotFound:
		return false, nil
	}
	return false, store.refusal(reply, action)
}

func (store Store) createdOf(reply answer) error {
	refusal := store.refusal(reply, "create the bucket")
	if reply.status == http.StatusOK || refusal.Code == store.ownedCode() {
		return nil
	}
	return refusal
}

func (store Store) send(method string, path string, query url.Values, payload []byte, action string) (answer, error) {
	request, err := http.NewRequest(method, store.address(path), bytes.NewReader(payload))
	if err != nil {
		return answer{}, store.unreachable(action, err)
	}
	request.URL.RawQuery = query.Encode()
	store.signer.Sign(request, payload)
	response, err := store.client.Do(request)
	if err != nil {
		return answer{}, store.unreachable(action, err)
	}
	defer response.Body.Close()
	body, _ := io.ReadAll(io.LimitReader(response.Body, store.bodyLimit()))
	return answer{status: response.StatusCode, kind: response.Header.Get("Content-Type"), body: body}, nil
}

func (store Store) address(path string) string {
	return strings.TrimRight(store.place.Endpoint, "/") + store.signer.escapedPath(path)
}

func (store Store) unreachable(action string, err error) error {
	return store.logged(&RemoteError{Action: action, Unreachable: true, Detail: err.Error()})
}

func (store Store) refusal(reply answer, action string) *RemoteError {
	found := serviceError{}
	_ = xml.Unmarshal(reply.body, &found)
	return store.logged(&RemoteError{Action: action, Status: reply.status, Code: found.Code, Unreachable: store.isGuardRefusal(reply), Detail: found.Message})
}

func (Store) isGuardRefusal(reply answer) bool {
	return reply.status == http.StatusForbidden && strings.HasPrefix(reply.kind, "text/plain")
}

func (Store) logged(problem *RemoteError) *RemoteError {
	fmt.Fprintln(os.Stderr, "wharf: bucket error: "+problem.Error())
	return problem
}
