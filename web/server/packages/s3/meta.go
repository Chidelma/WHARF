package s3

import (
	"net/http"
	"strings"
)

type Meta struct{}

func (Meta) kept() []string {
	return []string{"cache-control", "content-disposition", "content-encoding", "content-language", "content-type", "expires"}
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
