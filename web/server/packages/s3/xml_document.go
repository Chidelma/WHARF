package s3

import "strings"

type XMLDocument struct {
	text strings.Builder
}

func (XMLDocument) header() string {
	return `<?xml version="1.0" encoding="UTF-8"?>`
}

func (XMLDocument) namespace() string {
	return ` xmlns="http://s3.amazonaws.com/doc/2006-03-01/"`
}

func NewXMLDocument() *XMLDocument {
	document := &XMLDocument{}
	document.text.WriteString(document.header())
	return document
}

func (document *XMLDocument) Root(tag string, inner func()) {
	document.wrap(tag, document.namespace(), inner)
}

func (document *XMLDocument) Element(tag string, inner func()) {
	document.wrap(tag, "", inner)
}

func (document *XMLDocument) Text(tag string, value string) {
	document.Element(tag, func() {
		document.text.WriteString(document.escaped(value))
	})
}

func (document *XMLDocument) Finish() string {
	return document.text.String()
}

func (document *XMLDocument) wrap(tag string, attributes string, inner func()) {
	document.text.WriteString("<" + tag + attributes + ">")
	inner()
	document.text.WriteString("</" + tag + ">")
}

func (XMLDocument) escaped(value string) string {
	return strings.NewReplacer("&", "&amp;", "<", "&lt;", ">", "&gt;", `"`, "&quot;", "'", "&apos;").Replace(value)
}
