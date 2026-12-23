package s3

import (
	"net/http"
	"slices"
	"strings"
)

type Meta struct{}

func (Meta) prefix() string {
	return "x-amz-meta-"
}

func (Meta) mostBytes() int {
	return 2048
}

func (Meta) encodingName() string {
	return "content-encoding"
}

func (Meta) kept() []string {
	return []string{"cache-control", "content-disposition", "content-encoding", "content-language", "content-type", "expires"}
}

func (meta Meta) From(headers http.Header) (map[string]string, error) {
	values := meta.collected(headers)
	return values, meta.fits(values)
}

func (meta Meta) collected(headers http.Header) map[string]string {
	values := map[string]string{}
	for name, sent := range headers {
		meta.collect(values, strings.ToLower(name), sent)
	}
	return values
}

func (meta Meta) collect(values map[string]string, name string, sent []string) {
	if meta.isKept(name) {
		meta.store(values, name, meta.own(name, sent[len(sent)-1]))
	}
}

func (meta Meta) isKept(name string) bool {
	return strings.HasPrefix(name, meta.prefix()) || slices.Contains(meta.kept(), name)
}

func (Meta) store(values map[string]string, name string, value string) {
	if value != "" {
		values[name] = value
	}
}

func (meta Meta) own(name string, value string) string {
	if name != meta.encodingName() {
		return value
	}
	return meta.withoutChunked(value)
}

func (meta Meta) withoutChunked(value string) string {
	codings := []string{}
	for _, coding := range strings.Split(value, ",") {
		codings = append(codings, strings.TrimSpace(coding))
	}
	others := slices.DeleteFunc(codings, func(coding string) bool {
		return coding == PutDetails{}.awsChunked()
	})
	return strings.Join(others, ", ")
}

func (meta Meta) fits(values map[string]string) error {
	total := 0
	for name, value := range values {
		total += len(name) + len(value)
	}
	return Verdict{}.Refuse(total > meta.mostBytes(), Faults{}.MetadataTooLarge())
}

func (meta Meta) Apply(header http.Header, values map[string]string) {
	meta.setAll(header, values)
}

func (meta Meta) AskedFor(values map[string]string) map[string]string {
	return meta.askAll(values, meta.kept())
}

func (meta Meta) setAll(header http.Header, values map[string]string) {
	for name, value := range values {
		meta.set(header, name, value)
	}
}

func (meta Meta) askAll(values map[string]string, names []string) map[string]string {
	asked := map[string]string{}
	for _, name := range names {
		meta.ask(asked, values, name)
	}
	return asked
}

func (Meta) set(header http.Header, name string, value string) {
	if !strings.ContainsAny(value, "\r\n\x00") {
		header.Set(name, value)
	}
}

func (Meta) ask(asked map[string]string, values map[string]string, name string) {
	value, found := values["response-"+name]
	if found {
		asked[name] = value
	}
}
