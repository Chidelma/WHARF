package remote

import (
	"net/http"
	"strings"
	"testing"
	"time"

	"wharf/testkit"
)

func exampleSigner(key AccessKey) Signer {
	signer := NewSigner(key, "us-east-1")
	signer.now = func() time.Time {
		return time.Date(2013, 5, 24, 0, 0, 0, 0, time.UTC)
	}
	return signer
}

func TestTheSignerMatchesTheAwsExample(t *testing.T) {
	request, _ := http.NewRequest(http.MethodGet, "https://examplebucket.s3.amazonaws.com/test.txt", nil)
	request.Header.Set("Range", "bytes=0-9")
	exampleSigner(AccessKey{Id: "EXAMPLEID", Secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"}).Sign(request, nil)
	testkit.NewCheck(t).Equal("AWS4-HMAC-SHA256 Credential=EXAMPLEID/20130524/us-east-1/s3/aws4_request, SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41", request.Header.Get("Authorization"))
}

func TestTheSignerSendsTheSessionTokenAndSortsTheQuery(t *testing.T) {
	request, _ := http.NewRequest(http.MethodGet, "https://bucket.s3.amazonaws.com/a%20b/?b=2&a=1+2", nil)
	exampleSigner(AccessKey{Id: "id", Secret: "secret", Token: "token"}).Sign(request, nil)
	testkit.NewCheck(t).Equal("token", request.Header.Get("X-Amz-Security-Token"))
	testkit.NewCheck(t).True(strings.Contains(request.Header.Get("Authorization"), "x-amz-security-token"))
	testkit.NewCheck(t).Equal("a=1%202&b=2", exampleSigner(AccessKey{}).canonicalQuery(request.URL))
	testkit.NewCheck(t).Equal("/a%20b/", exampleSigner(AccessKey{}).escapedPath(request.URL.Path))
}

func TestAnAccessKeyNeverPrintsItsSecret(t *testing.T) {
	key := AccessKey{Id: "id", Secret: "very-secret"}
	testkit.NewCheck(t).Equal("AccessKey{id, <hidden>}", key.String())
	testkit.NewCheck(t).Equal("AccessKey{id, <hidden>}", key.GoString())
}
