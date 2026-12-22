package remote

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"net/http"
	"net/url"
	"sort"
	"strings"
	"time"
)

type Signer struct {
	key    AccessKey
	region string
	now    func() time.Time
}

func NewSigner(key AccessKey, region string) Signer {
	return Signer{key: key, region: region, now: time.Now}
}

func (Signer) algorithm() string {
	return "AWS4-HMAC-SHA256"
}

func (Signer) service() string {
	return "s3"
}

func (Signer) ending() string {
	return "aws4_request"
}

func (Signer) timeLayout() string {
	return "20060102T150405Z"
}

func (Signer) dateLength() int {
	return 8
}

func (signer Signer) Sign(request *http.Request, payload []byte) {
	signer.SignHash(request, signer.hashOf(payload))
}

func (signer Signer) SignHash(request *http.Request, payloadHash string) {
	moment := signer.now().UTC().Format(signer.timeLayout())
	request.URL.RawQuery = signer.canonicalQuery(request.URL)
	request.Header.Set("X-Amz-Date", moment)
	request.Header.Set("X-Amz-Content-Sha256", payloadHash)
	signer.setToken(request)
	names, headerText := signer.canonicalHeaders(request)
	canonical := strings.Join([]string{request.Method, signer.escapedPath(request.URL.Path), request.URL.RawQuery, headerText, names, payloadHash}, "\n")
	scope := strings.Join([]string{moment[:signer.dateLength()], signer.region, signer.service(), signer.ending()}, "/")
	toSign := strings.Join([]string{signer.algorithm(), moment, scope, signer.hashOf([]byte(canonical))}, "\n")
	signature := hex.EncodeToString(signer.mac(signer.signingKey(moment[:signer.dateLength()]), toSign))
	request.Header.Set("Authorization", signer.algorithm()+" Credential="+signer.key.Id+"/"+scope+", SignedHeaders="+names+", Signature="+signature)
}

func (signer Signer) setToken(request *http.Request) {
	if signer.key.Token != "" {
		request.Header.Set("X-Amz-Security-Token", signer.key.Token)
	}
}

func (signer Signer) signingKey(date string) []byte {
	key := signer.mac([]byte("AWS4"+signer.key.Secret), date)
	key = signer.mac(key, signer.region)
	key = signer.mac(key, signer.service())
	return signer.mac(key, signer.ending())
}

func (Signer) mac(key []byte, text string) []byte {
	digest := hmac.New(sha256.New, key)
	digest.Write([]byte(text))
	return digest.Sum(nil)
}

func (Signer) hashOf(data []byte) string {
	sum := sha256.Sum256(data)
	return hex.EncodeToString(sum[:])
}

func (signer Signer) canonicalHeaders(request *http.Request) (string, string) {
	values := signer.headerValues(request)
	names := signer.sortedKeys(values)
	return strings.Join(names, ";"), signer.headerLines(names, values)
}

func (Signer) headerValues(request *http.Request) map[string]string {
	values := map[string]string{"host": request.URL.Host}
	for name := range request.Header {
		values[strings.ToLower(name)] = strings.TrimSpace(request.Header.Get(name))
	}
	return values
}

func (Signer) headerLines(names []string, values map[string]string) string {
	lines := make([]string, len(names))
	for index, name := range names {
		lines[index] = name + ":" + values[name] + "\n"
	}
	return strings.Join(lines, "")
}

func (Signer) sortedKeys(values map[string]string) []string {
	keys := make([]string, 0, len(values))
	for key := range values {
		keys = append(keys, key)
	}
	sort.Strings(keys)
	return keys
}

func (signer Signer) escapedPath(path string) string {
	parts := strings.Split(path, "/")
	for index, part := range parts {
		parts[index] = signer.escaped(part)
	}
	return "/" + strings.TrimPrefix(strings.Join(parts, "/"), "/")
}

func (signer Signer) canonicalQuery(address *url.URL) string {
	query := address.Query()
	keys := make([]string, 0, len(query))
	for key := range query {
		keys = append(keys, signer.escaped(key)+"="+signer.escaped(query.Get(key)))
	}
	sort.Strings(keys)
	return strings.Join(keys, "&")
}

func (Signer) escaped(text string) string {
	return strings.ReplaceAll(url.QueryEscape(text), "+", "%20")
}
