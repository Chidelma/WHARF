package s3_test

import (
	"crypto/sha256"
	"encoding/hex"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/s3"
	"wharf/testkit"
	"wharf/volumes"
)

type fixedMounts struct {
	paths []string
}

func (mounts fixedMounts) NetworkMounts() []string {
	return mounts.paths
}

type noSpace struct{}

func (noSpace) SpaceOf(path string) *volumes.Space {
	return nil
}

type rig struct {
	t       *testing.T
	gateway s3.Gateway
	config  string
	drive   string
	folder  string
	at      time.Time
}

type answer struct {
	status int
	header http.Header
	body   string
}

func newRig(t *testing.T) rig {
	root := t.TempDir()
	drive, config := filepath.Join(root, "drive"), filepath.Join(root, "config")
	folder := filepath.Join(drive, "Apps", "demo")
	for _, path := range []string{config, filepath.Join(folder, "sub"), filepath.Join(folder, ".wharf-trash")} {
		testkit.NewCheck(t).NoError(os.MkdirAll(path, 0o700))
	}
	set := rig{t: t, config: config, drive: drive, folder: folder, at: time.Now().UTC().Truncate(time.Second)}
	set.settings(`{"shared_drives":[{"path":"DRIVE","access":"read-write"}]}`)
	set.apps(`{"apps":[{"name":"demo","drive":"DRIVE","access_key":"AK","secret_key":"SK","allow":["127.0.0.1"],"keys":[{"name":"reader","access_key":"LK","secret_key":"LS","prefix":"sub/","read_only":true}]}]}`)
	set.write("a b.txt", "hello")
	set.write("sub/b.txt", "bee")
	set.write("sub-c.txt", "sea")
	set.write(".DS_Store", "x")
	set.write(".wharf-trash/old.txt", "x")
	set.gateway = set.gatewayOn(drive)
	t.Setenv("WHARF_CONFIG", filepath.Join(config, "server.json"))
	return set
}

func (set rig) gatewayOn(mounts ...string) s3.Gateway {
	list := volumes.NewVolumeList(fixedMounts{paths: mounts}, noSpace{}, time.Second)
	return s3.NewGateway(list, func() time.Time { return set.at })
}

func (set rig) settings(text string) {
	set.save("server.json", text)
}

func (set rig) apps(text string) {
	set.save("apps.json", text)
}

func (set rig) save(name string, text string) {
	text = strings.ReplaceAll(text, "DRIVE", set.drive)
	testkit.NewCheck(set.t).NoError(os.WriteFile(filepath.Join(set.config, name), []byte(text), 0o600))
}

func (set rig) write(name string, text string) string {
	path := filepath.Join(set.folder, name)
	testkit.NewCheck(set.t).NoError(os.MkdirAll(filepath.Dir(path), 0o700))
	testkit.NewCheck(set.t).NoError(os.WriteFile(path, []byte(text), 0o600))
	return path
}

func (set rig) request(method string, target string) *http.Request {
	request := httptest.NewRequest(method, target, nil)
	request.Header.Set("X-Forwarded-For", "127.0.0.1")
	return request
}

func (set rig) sign(request *http.Request, access string, secret string) *http.Request {
	stamp := set.at.Format("20060102T150405Z")
	scope := s3.Scope{AccessKey: access, Date: stamp[:8], Region: "us-east-1"}
	request.Header.Set("X-Amz-Date", stamp)
	request.Header.Set("X-Amz-Content-Sha256", "UNSIGNED-PAYLOAD")
	claim := s3.Claim{SignedHeaders: []string{"host", "x-amz-content-sha256", "x-amz-date"}, Payload: "UNSIGNED-PAYLOAD"}
	signature := set.signature(request, claim, scope, secret)
	request.Header.Set("Authorization", "AWS4-HMAC-SHA256 Credential="+access+"/"+scope.Text()+", SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature="+signature)
	return request
}

func (set rig) signature(request *http.Request, claim s3.Claim, scope s3.Scope, secret string) string {
	digest := sha256.Sum256([]byte(s3.CanonicalRequest{}.Text(request, claim)))
	text := "AWS4-HMAC-SHA256\n" + request.Header.Get("X-Amz-Date") + "\n" + scope.Text() + "\n" + hex.EncodeToString(digest[:])
	return hex.EncodeToString(s3.NewSigningKey(secret, scope).Sign(text))
}

func (set rig) signed(method string, target string) *http.Request {
	return set.sign(set.request(method, target), "AK", "SK")
}

func (set rig) limited(target string) *http.Request {
	return set.sign(set.request(http.MethodGet, target), "LK", "LS")
}

func (set rig) read(response *http.Response) answer {
	data, err := io.ReadAll(response.Body)
	testkit.NewCheck(set.t).NoError(err)
	testkit.NewCheck(set.t).NoError(response.Body.Close())
	return answer{status: response.StatusCode, header: response.Header, body: string(data)}
}

func (set rig) buckets(request *http.Request) answer {
	return set.read(set.gateway.Buckets(request))
}

func (set rig) bucket(target string) answer {
	return set.read(set.gateway.Bucket(set.signed(http.MethodGet, target)))
}

func (set rig) object(target string) answer {
	return set.read(set.gateway.Object(set.signed(http.MethodGet, target)))
}

func (set rig) expect(got answer, status int, parts ...string) {
	set.t.Helper()
	testkit.NewCheck(set.t).True(got.status == status)
	for _, part := range parts {
		if !strings.Contains(got.body, part) {
			set.t.Fatalf("missing %q in %q", part, got.body)
		}
	}
}
