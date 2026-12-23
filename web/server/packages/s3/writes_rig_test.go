package s3_test

import (
	"crypto/md5"
	"encoding/hex"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"wharf/s3"
	"wharf/testkit"
)

func (set rig) headed(method string, target string, body string, pairs ...string) *http.Request {
	request := set.request(method, target)
	request.Header.Set("Content-Length", strconv.Itoa(len(body)))
	for index := 0; index+1 < len(pairs); index += 2 {
		request.Header.Set(pairs[index], pairs[index+1])
	}
	return request
}

func (set rig) signAll(request *http.Request, access string, secret string) *http.Request {
	stamp := set.at.Format("20060102T150405Z")
	scope := s3.Scope{AccessKey: access, Date: stamp[:8], Region: "us-east-1"}
	request.Header.Set("X-Amz-Date", stamp)
	if request.Header.Get("X-Amz-Content-Sha256") == "" {
		request.Header.Set("X-Amz-Content-Sha256", "UNSIGNED-PAYLOAD")
	}
	names := []string{"host"}
	for name := range request.Header {
		if strings.HasPrefix(strings.ToLower(name), "x-amz-") {
			names = append(names, strings.ToLower(name))
		}
	}
	slices.Sort(names)
	claim := s3.Claim{SignedHeaders: names, Payload: request.Header.Get("X-Amz-Content-Sha256")}
	signature := set.signature(request, claim, scope, secret)
	request.Header.Set("Authorization", "AWS4-HMAC-SHA256 Credential="+access+"/"+scope.Text()+", SignedHeaders="+strings.Join(names, ";")+", Signature="+signature)
	return request
}

func (set rig) asked(method string, target string, body string, pairs ...string) *http.Request {
	return set.signAll(set.headed(method, target, body, pairs...), "AK", "SK")
}

func (set rig) bodyFile(body string) string {
	path := filepath.Join(set.t.TempDir(), "body")
	testkit.NewCheck(set.t).NoError(os.WriteFile(path, []byte(body), 0o600))
	return path
}

func (set rig) put(target string, body string, pairs ...string) answer {
	return set.read(set.gateway.Put(set.asked(http.MethodPut, target, body, pairs...), set.bodyFile(body)))
}

func (set rig) post(target string, body string, pairs ...string) answer {
	return set.read(set.gateway.Post(set.asked(http.MethodPost, target, body, pairs...), set.bodyFile(body)))
}

func (set rig) remove(target string) answer {
	return set.read(set.gateway.Delete(set.asked(http.MethodDelete, target, "")))
}

func (set rig) toBucket(method string, target string, body string, pairs ...string) answer {
	request := set.asked(method, target, body, pairs...)
	request.Body = io.NopCloser(strings.NewReader(body))
	return set.read(set.gateway.WriteBucket(request))
}

func (set rig) head(target string) answer {
	return set.read(set.gateway.Object(set.asked(http.MethodHead, target, "")))
}

func (set rig) text(name string) string {
	data, err := os.ReadFile(filepath.Join(set.folder, name))
	testkit.NewCheck(set.t).NoError(err)
	return string(data)
}

func (set rig) exists(name string) bool {
	_, err := os.Lstat(filepath.Join(set.folder, name))
	return err == nil
}

func (set rig) leftovers() []string {
	found := []string{}
	_ = filepath.WalkDir(set.folder, func(path string, _ os.DirEntry, _ error) error {
		if strings.HasSuffix(path, ".wharf-upload") || strings.HasSuffix(path, ".work") {
			found = append(found, path)
		}
		return nil
	})
	return found
}

func etagOf(text string) string {
	digest := md5.Sum([]byte(text))
	return `"` + hex.EncodeToString(digest[:]) + `"`
}

func (set rig) started(target string, pairs ...string) string {
	got := set.post(target+"?uploads", "", pairs...)
	set.expect(got, http.StatusOK, "<InitiateMultipartUploadResult")
	found := regexp.MustCompile(`<UploadId>([0-9a-f]+)</UploadId>`).FindStringSubmatch(got.body)
	testkit.NewCheck(set.t).True(len(found) == 2)
	return found[1]
}

func completion(parts ...string) string {
	text := "<CompleteMultipartUpload>"
	for index := 0; index+1 < len(parts); index += 2 {
		text += "<Part><PartNumber>" + parts[index] + "</PartNumber><ETag>" + parts[index+1] + "</ETag></Part>"
	}
	return text + "</CompleteMultipartUpload>"
}
