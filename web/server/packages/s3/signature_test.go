package s3_test

import (
	"net/http"
	"net/http/httptest"
	"testing"
	"time"

	"wharf/s3"
	"wharf/testkit"
)

// tachyon: example secrets

const amazonSecret = "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"

const emptyHash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"

const amazonCredential = "AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request"

func amazonTime() time.Time {
	return time.Date(2013, 5, 24, 0, 0, 0, 0, time.UTC)
}

func amazonRequest(target string, names string, signature string) *http.Request {
	request := httptest.NewRequest(http.MethodGet, "https://examplebucket.s3.amazonaws.com"+target, nil)
	request.Header.Set("X-Amz-Content-Sha256", emptyHash)
	request.Header.Set("X-Amz-Date", "20130524T000000Z")
	request.Header.Set("Authorization", "AWS4-HMAC-SHA256 Credential="+amazonCredential+",SignedHeaders="+names+",Signature="+signature)
	return request
}

func checkAmazon(t *testing.T, request *http.Request, now time.Time) error {
	signed, err := s3.ReadSignedRequest(request)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("AKIAIOSFODNN7EXAMPLE", signed.AccessKey())
	return signed.Check(amazonSecret, now)
}

func TestTheAmazonExampleForAPartOfAFileIsRight(t *testing.T) {
	request := amazonRequest("/test.txt", "host;range;x-amz-content-sha256;x-amz-date", "f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41")
	request.Header.Set("Range", "bytes=0-9")
	testkit.NewCheck(t).NoError(checkAmazon(t, request, amazonTime()))
}

func TestTheAmazonExampleForAListIsRight(t *testing.T) {
	request := amazonRequest("/?max-keys=2&prefix=J", "host;x-amz-content-sha256;x-amz-date", "34b48302e7b5fa45bde8084f4b7868a86f0a534bc59db6670ed5711ef69dc6f7")
	testkit.NewCheck(t).NoError(checkAmazon(t, request, amazonTime()))
}

func TestTheAmazonExampleForALinkIsRight(t *testing.T) {
	query := "X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIAIOSFODNN7EXAMPLE%2F20130524%2Fus-east-1%2Fs3%2Faws4_request&X-Amz-Date=20130524T000000Z&X-Amz-Expires=86400&X-Amz-SignedHeaders=host&X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
	request := httptest.NewRequest(http.MethodGet, "https://examplebucket.s3.amazonaws.com/test.txt?"+query, nil)
	testkit.NewCheck(t).NoError(checkAmazon(t, request, amazonTime().Add(time.Hour)))
}
