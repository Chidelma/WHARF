package s3_test

import (
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/s3"
	"wharf/testkit"
)

func TestTheOnlyBucketIsListed(t *testing.T) {
	set := newRig(t)
	got := set.buckets(set.signed(http.MethodGet, "/"))
	set.expect(got, http.StatusOK, "<Name>demo</Name>", "<ID>wharf</ID>", "<CreationDate>")
	testkit.NewCheck(t).Equal("Wharf", got.header.Get("Server"))
	head := set.buckets(set.signed(http.MethodHead, "/"))
	testkit.NewCheck(t).Equal("", head.body)
}

func TestARootFolderThatIsGoneHasTheFirstDay(t *testing.T) {
	text := s3.NewBucketList(s3.Place{Bucket: "demo", Folder: "/nowhere-at-all"}).XML()
	testkit.NewCheck(t).True(strings.Contains(text, "1970-01-01T00:00:00.000Z"))
}

func TestAFlatListShowsEveryFileInOrder(t *testing.T) {
	set := newRig(t)
	got := set.bucket("/demo?list-type=2")
	set.expect(got, http.StatusOK, "<Name>demo</Name>", "<KeyCount>3</KeyCount>", "<IsTruncated>false</IsTruncated>", "<Size>5</Size>")
	first, second, third := strings.Index(got.body, "<Key>a b.txt</Key>"), strings.Index(got.body, "<Key>sub-c.txt</Key>"), strings.Index(got.body, "<Key>sub/b.txt</Key>")
	testkit.NewCheck(t).True(first > 0 && first < second && second < third)
	testkit.NewCheck(t).True(!strings.Contains(got.body, "old.txt") && !strings.Contains(got.body, "DS_Store"))
}

func TestAListWithADelimiterRollsUpFolders(t *testing.T) {
	set := newRig(t)
	got := set.bucket("/demo?list-type=2&delimiter=%2F")
	set.expect(got, http.StatusOK, "<CommonPrefixes><Prefix>sub/</Prefix></CommonPrefixes>", "<Delimiter>/</Delimiter>", "<KeyCount>3</KeyCount>")
	testkit.NewCheck(t).True(!strings.Contains(got.body, "sub/b.txt"))
}

func TestAShortListGivesATokenForTheNextPage(t *testing.T) {
	set := newRig(t)
	first := set.bucket("/demo?list-type=2&max-keys=1")
	set.expect(first, http.StatusOK, "<IsTruncated>true</IsTruncated>", "<NextContinuationToken>6120622e747874</NextContinuationToken>")
	next := set.bucket("/demo?list-type=2&max-keys=1&continuation-token=6120622e747874")
	set.expect(next, http.StatusOK, "<Key>sub-c.txt</Key>", "<ContinuationToken>6120622e747874</ContinuationToken>")
	after := set.bucket("/demo?list-type=2&start-after=sub-c.txt")
	set.expect(after, http.StatusOK, "<StartAfter>sub-c.txt</StartAfter>", "<KeyCount>1</KeyCount>")
}

func TestTheFirstKindOfListUsesAMarker(t *testing.T) {
	set := newRig(t)
	first := set.bucket("/demo?max-keys=1")
	set.expect(first, http.StatusOK, "<Marker></Marker>", "<NextMarker>a b.txt</NextMarker>")
	next := set.bucket("/demo?marker=sub-c.txt")
	set.expect(next, http.StatusOK, "<Marker>sub-c.txt</Marker>", "<Key>sub/b.txt</Key>")
}

func TestAListCanCodeNamesForAWebAddress(t *testing.T) {
	set := newRig(t)
	got := set.bucket("/demo?encoding-type=url&prefix=a")
	set.expect(got, http.StatusOK, "<Key>a%20b.txt</Key>", "<EncodingType>url</EncodingType>", "<Prefix>a</Prefix>")
}

func TestAPrefixWalksIntoAFolder(t *testing.T) {
	set := newRig(t)
	set.expect(set.bucket("/demo?list-type=2&prefix=sub%2F"), http.StatusOK, "<Key>sub/b.txt</Key>", "<KeyCount>1</KeyCount>")
	set.expect(set.bucket("/demo?list-type=2&prefix=sub%2Fz"), http.StatusOK, "<KeyCount>0</KeyCount>")
}

func TestHiddenAndMissingFoldersListNothing(t *testing.T) {
	set := newRig(t)
	for _, prefix := range []string{".wharf-trash%2F", "missing%2F", "a%2F%2Fb%2F", "a%20b.txt%2F"} {
		set.expect(set.bucket("/demo?list-type=2&prefix="+prefix), http.StatusOK, "<KeyCount>0</KeyCount>")
	}
}

func TestOddListRequestsAreRefused(t *testing.T) {
	set := newRig(t)
	for _, query := range []string{"delimiter=x", "uploads", "acl", "versions"} {
		set.expect(set.bucket("/demo?"+query), http.StatusNotImplemented, "<Code>NotImplemented</Code>")
	}
	set.expect(set.bucket("/demo?max-keys=abc"), http.StatusBadRequest, "max-keys must be a number.")
	set.expect(set.bucket("/demo?list-type=2&continuation-token=zz"), http.StatusBadRequest, "The continuation token is not valid.")
}

func TestABucketAnswersItsPlaceAndAHeadRequest(t *testing.T) {
	set := newRig(t)
	set.expect(set.bucket("/demo?location"), http.StatusOK, "<LocationConstraint")
	head := set.read(set.gateway.Bucket(set.signed(http.MethodHead, "/demo")))
	testkit.NewCheck(t).True(head.status == http.StatusOK && head.body == "")
}

func TestAnotherBucketIsDenied(t *testing.T) {
	set := newRig(t)
	set.expect(set.bucket("/other"), http.StatusForbidden, "<Code>AccessDenied</Code>")
	set.expect(set.object("/other/a.txt"), http.StatusForbidden, "<Code>AccessDenied</Code>")
}

func TestALimitedKeyOnlySeesItsFolder(t *testing.T) {
	set := newRig(t)
	set.expect(set.read(set.gateway.Bucket(set.limited("/demo?list-type=2"))), http.StatusForbidden, "AccessDenied")
	set.expect(set.read(set.gateway.Bucket(set.limited("/demo?list-type=2&prefix=sub%2F"))), http.StatusOK, "sub/b.txt")
	set.expect(set.read(set.gateway.Object(set.limited("/demo/a%20b.txt"))), http.StatusForbidden, "AccessDenied")
	set.expect(set.read(set.gateway.Object(set.limited("/demo/sub/b.txt"))), http.StatusOK, "bee")
}

func TestAWrongRequestGetsTheAmazonError(t *testing.T) {
	set := newRig(t)
	cases := map[string]func(*http.Request){
		"<Code>AccessDenied</Code>":                 func(request *http.Request) { request.Header.Del("Authorization") },
		"<Code>InvalidRequest</Code>":               func(request *http.Request) { request.Header.Set("Authorization", "AWS key:signature") },
		"<Code>AuthorizationHeaderMalformed</Code>": func(request *http.Request) { request.Header.Set("Authorization", "AWS4-HMAC-SHA256 Credential=a/b") },
		"The host header and every x-amz":           func(request *http.Request) { request.Header.Set("X-Amz-Extra", "1") },
		"<Code>InvalidArgument</Code>":              func(request *http.Request) { request.Header.Set("X-Amz-Content-Sha256", "nonsense") },
		"<Code>SignatureDoesNotMatch</Code>":        func(request *http.Request) { request.URL.RawQuery = "list-type=2" },
	}
	for code, change := range cases {
		request := set.signed(http.MethodGet, "/demo")
		change(request)
		got := set.read(set.gateway.Bucket(request))
		if !strings.Contains(got.body, code) {
			t.Fatalf("missing %q in %q", code, got.body)
		}
	}
}

func TestAnUnknownKeyAndAWrongSecretAreRefused(t *testing.T) {
	set := newRig(t)
	set.expect(set.read(set.gateway.Bucket(set.sign(set.request(http.MethodGet, "/demo"), "NOBODY", "SK"))), http.StatusForbidden, "InvalidAccessKeyId")
	set.expect(set.read(set.gateway.Bucket(set.sign(set.request(http.MethodGet, "/demo"), "AK", "other"))), http.StatusForbidden, "SignatureDoesNotMatch")
}

func TestAnOldRequestCannotBeSentAgain(t *testing.T) {
	set := newRig(t)
	request := set.signed(http.MethodGet, "/demo")
	later := set
	later.at = set.at.Add(16 * time.Minute)
	later.gateway = later.gatewayOn(set.drive)
	later.expect(later.read(later.gateway.Bucket(request)), http.StatusForbidden, "RequestTimeTooSkewed")
}

func TestADateThatDoesNotFitTheKeyIsRefused(t *testing.T) {
	set := newRig(t)
	request := set.signed(http.MethodGet, "/demo")
	scope := s3.Scope{AccessKey: "AK", Date: "19990101", Region: "us-east-1"}
	claim := s3.Claim{SignedHeaders: []string{"host", "x-amz-content-sha256", "x-amz-date"}, Payload: "UNSIGNED-PAYLOAD"}
	signature := set.signature(request, claim, scope, "SK")
	request.Header.Set("Authorization", "AWS4-HMAC-SHA256 Credential=AK/"+scope.Text()+", SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature="+signature)
	signed, err := s3.ReadSignedRequest(request)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("AuthorizationHeaderMalformed: The authorization of this request is not complete or not well-formed.", signed.Check("SK", set.at).Error())
}

func (set rig) link(expires string, at time.Time) *http.Request {
	stamp := at.Format("20060102T150405Z")
	scope := s3.Scope{AccessKey: "AK", Date: stamp[:8], Region: "us-east-1"}
	query := "X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AK%2F" + stamp[:8] + "%2Fus-east-1%2Fs3%2Faws4_request&X-Amz-Date=" + stamp + "&X-Amz-Expires=" + expires + "&X-Amz-SignedHeaders=host"
	request := httptest.NewRequest(http.MethodGet, "/demo/a%20b.txt?"+query, nil)
	request.Header.Set("X-Forwarded-For", "127.0.0.1")
	claim := s3.Claim{SignedHeaders: []string{"host"}, Payload: "UNSIGNED-PAYLOAD"}
	request.Header.Set("X-Amz-Date", stamp)
	signature := set.signature(request, claim, scope, "SK")
	request.Header.Del("X-Amz-Date")
	request.URL.RawQuery = query + "&X-Amz-Signature=" + signature
	return request
}

func TestASignedLinkOpensAFileUntilItEnds(t *testing.T) {
	set := newRig(t)
	set.expect(set.read(set.gateway.Object(set.link("600", set.at.Add(-5*time.Minute)))), http.StatusOK, "hello")
	set.expect(set.read(set.gateway.Object(set.link("60", set.at.Add(-2*time.Minute)))), http.StatusForbidden, "Request has expired")
	set.expect(set.read(set.gateway.Object(set.link("600", set.at.Add(time.Hour)))), http.StatusForbidden, "Request has expired")
	for _, expires := range []string{"0", "604801", "soon"} {
		set.expect(set.read(set.gateway.Object(set.link(expires, set.at))), http.StatusBadRequest, "AuthorizationHeaderMalformed")
	}
	old := set.link("600", set.at)
	old.URL.RawQuery = strings.Replace(old.URL.RawQuery, "AWS4-HMAC-SHA256", "AWS2", 1)
	set.expect(set.read(set.gateway.Object(old)), http.StatusBadRequest, "InvalidRequest")
}

func TestAnAddressThatIsNotAllowedIsRefusedAndKept(t *testing.T) {
	set := newRig(t)
	request := set.signed(http.MethodGet, "/demo")
	request.Header.Set("X-Forwarded-For", "203.0.113.9")
	set.expect(set.read(set.gateway.Bucket(request)), http.StatusForbidden, "The security group demo does not allow the address 203.0.113.9.")
	kept, err := os.ReadFile(filepath.Join(set.config, "app_refusals.json"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(strings.Contains(string(kept), "203.0.113.9"))
}

func TestARequestWithNoAddressIsRefused(t *testing.T) {
	set := newRig(t)
	request := set.signed(http.MethodGet, "/demo")
	request.Header.Del("X-Forwarded-For")
	request.RemoteAddr = ""
	set.expect(set.read(set.gateway.Bucket(request)), http.StatusForbidden, "does not allow the address of this request.")
}

func TestADriveThatIsAwayMakesTheAppWait(t *testing.T) {
	set := newRig(t)
	set.gateway = set.gatewayOn()
	set.expect(set.bucket("/demo"), http.StatusServiceUnavailable, "<Code>ServiceUnavailable</Code>")
}

func TestTheFolderOfAnAppIsMadeAgain(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.RemoveAll(set.folder))
	set.expect(set.bucket("/demo?list-type=2"), http.StatusOK, "<KeyCount>0</KeyCount>")
	info, err := os.Stat(set.folder)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(info.IsDir())
}

func TestAProblemOnTheServerIsAnInternalError(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.RemoveAll(filepath.Join(set.drive, "Apps")))
	testkit.NewCheck(t).NoError(os.WriteFile(filepath.Join(set.drive, "Apps"), nil, 0o600))
	set.expect(set.bucket("/demo"), http.StatusInternalServerError, "<Code>InternalError</Code>")
	set.apps(`{broken`)
	set.expect(set.bucket("/demo"), http.StatusInternalServerError, "<Code>InternalError</Code>")
	t.Setenv("WHARF_CONFIG", "")
	set.expect(set.bucket("/demo"), http.StatusInternalServerError, "WHARF_CONFIG")
	set.expect(set.object("/demo/a.txt"), http.StatusInternalServerError, "WHARF_CONFIG")
	set.expect(set.buckets(set.signed(http.MethodGet, "/")), http.StatusInternalServerError, "WHARF_CONFIG")
}

func TestAServerIsOpenedWithTheSystemDrives(t *testing.T) {
	newRig(t)
	got := s3.OpenGateway().Buckets(httptest.NewRequest(http.MethodGet, "/", nil))
	testkit.NewCheck(t).True(got.StatusCode == http.StatusForbidden)
}

func TestARequestIsMarkedAsSignedForS3(t *testing.T) {
	signed := httptest.NewRequest(http.MethodGet, "/demo?X-Amz-Algorithm=AWS4-HMAC-SHA256", nil)
	plain := httptest.NewRequest(http.MethodGet, "/demo", nil)
	bearer := httptest.NewRequest(http.MethodGet, "/demo", nil)
	bearer.Header.Set("Authorization", "Bearer x")
	testkit.NewCheck(t).True(s3.SignedMark{}.Present(signed))
	testkit.NewCheck(t).True(!s3.SignedMark{}.Present(plain) && !s3.SignedMark{}.Present(bearer))
}
