package s3

import (
	"cmp"
	"net/http"
	"strconv"
	"strings"
	"time"
)

type ClaimReader struct{}

func (ClaimReader) method() string {
	return "AWS4-HMAC-SHA256"
}

func (ClaimReader) payloadHeader() string {
	return "x-amz-content-sha256"
}

func (ClaimReader) linkMethod() string {
	return "X-Amz-Algorithm"
}

func (ClaimReader) longestSeconds() uint64 {
	return 7 * 24 * 60 * 60
}

func (reader ClaimReader) Read(request *http.Request) (Claim, error) {
	values := QueryReader{}.Values(request.URL.RawQuery)
	return reader.choose(request.Header, values)
}

func (reader ClaimReader) choose(headers http.Header, values map[string]string) (Claim, error) {
	header := headers.Get("Authorization")
	_, linked := values[reader.linkMethod()]
	switch {
	case header != "":
		return reader.fromHeader(header, headers)
	case linked:
		return reader.fromLink(values, headers)
	}
	return Claim{}, Faults{}.AccessDenied()
}

func (reader ClaimReader) fromHeader(header string, headers http.Header) (Claim, error) {
	rest, found := strings.CutPrefix(header, reader.method())
	fields := reader.fields(rest)
	scope, err := ParseScope(fields["Credential"])
	claim := Claim{
		Scope:         scope,
		SignedHeaders: reader.names(fields["SignedHeaders"]),
		Signature:     fields["Signature"],
		Time:          headers.Get("x-amz-date"),
		Payload:       headers.Get(reader.payloadHeader()),
	}
	switch {
	case !found:
		return Claim{}, Faults{}.OldSignature()
	case claim.Lacks(fields["SignedHeaders"]):
		return Claim{}, Faults{}.BadAuthorization()
	}
	return claim, err
}

func (reader ClaimReader) fromLink(values map[string]string, headers http.Header) (Claim, error) {
	seconds, numberErr := strconv.ParseUint(values["X-Amz-Expires"], 10, 64)
	scope, err := ParseScope(values["X-Amz-Credential"])
	claim := Claim{
		Scope:         scope,
		SignedHeaders: reader.names(values["X-Amz-SignedHeaders"]),
		Signature:     values["X-Amz-Signature"],
		Time:          values["X-Amz-Date"],
		Payload:       cmp.Or(headers.Get(reader.payloadHeader()), "UNSIGNED-PAYLOAD"),
		Linked:        true,
		Lasts:         time.Duration(seconds) * time.Second,
	}
	switch {
	case values[reader.linkMethod()] != reader.method():
		return Claim{}, Faults{}.OldSignature()
	case claim.Lacks(values["X-Amz-SignedHeaders"]) || reader.isOutside(seconds, numberErr):
		return Claim{}, Faults{}.BadAuthorization()
	}
	return claim, err
}

func (reader ClaimReader) isOutside(seconds uint64, err error) bool {
	return err != nil || seconds == 0 || seconds > reader.longestSeconds()
}

func (ClaimReader) fields(text string) map[string]string {
	fields := map[string]string{}
	for _, field := range strings.Split(text, ",") {
		name, value, _ := strings.Cut(strings.TrimSpace(field), "=")
		fields[name] = value
	}
	return fields
}

func (ClaimReader) names(text string) []string {
	return strings.Split(strings.ToLower(text), ";")
}
