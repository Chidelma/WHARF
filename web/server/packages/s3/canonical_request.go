package s3

import (
	"cmp"
	"net/http"
	"slices"
	"strings"
)

type CanonicalRequest struct{}

func (CanonicalRequest) signature() string {
	return "X-Amz-Signature"
}

func (canonical CanonicalRequest) Text(request *http.Request, claim Claim) string {
	path := KeyCode{}.URL(PercentText{}.Decode(request.URL.EscapedPath()))
	return strings.Join([]string{
		request.Method,
		path,
		canonical.query(request.URL.RawQuery),
		canonical.headers(request, claim.SignedHeaders),
		strings.Join(claim.SignedHeaders, ";"),
		claim.Payload,
	}, "\n")
}

func (canonical CanonicalRequest) query(raw string) string {
	pairs := slices.DeleteFunc(QueryReader{}.Pairs(raw), func(pair QueryPair) bool {
		return pair.Name == canonical.signature()
	})
	coded := canonical.coded(pairs)
	slices.SortFunc(coded, canonical.compare)
	return canonical.joined(coded)
}

func (canonical CanonicalRequest) coded(pairs []QueryPair) []QueryPair {
	coded := []QueryPair{}
	for _, pair := range pairs {
		coded = append(coded, QueryPair{Name: canonical.code(pair.Name), Value: canonical.code(pair.Value)})
	}
	return coded
}

func (CanonicalRequest) code(text string) string {
	return strings.ReplaceAll(KeyCode{}.URL(text), "/", "%2F")
}

func (CanonicalRequest) compare(left QueryPair, right QueryPair) int {
	return cmp.Or(strings.Compare(left.Name, right.Name), strings.Compare(left.Value, right.Value))
}

func (CanonicalRequest) joined(pairs []QueryPair) string {
	texts := []string{}
	for _, pair := range pairs {
		texts = append(texts, pair.Name+"="+pair.Value)
	}
	return strings.Join(texts, "&")
}

func (canonical CanonicalRequest) headers(request *http.Request, names []string) string {
	lines := strings.Builder{}
	for _, name := range names {
		lines.WriteString(name + ":" + canonical.values(request, name) + "\n")
	}
	return lines.String()
}

func (canonical CanonicalRequest) values(request *http.Request, name string) string {
	values := []string{}
	for _, value := range canonical.sent(request, name) {
		values = append(values, canonical.oneSpace(value))
	}
	return strings.Join(values, ",")
}

func (CanonicalRequest) sent(request *http.Request, name string) []string {
	if name == "host" {
		return []string{request.Host}
	}
	return request.Header.Values(name)
}

func (CanonicalRequest) oneSpace(text string) string {
	return strings.Join(strings.FieldsFunc(text, func(letter rune) bool {
		return letter == ' '
	}), " ")
}
