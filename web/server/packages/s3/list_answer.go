package s3

import (
	"slices"
	"strconv"
)

type ListAnswer struct{}

func (ListAnswer) prefixTag() string {
	return "Prefix"
}

func (answer ListAnswer) XML(bucket string, query ListQuery, listing Listing) string {
	document := NewXMLDocument()
	document.Root("ListBucketResult", func() {
		document.Text("Name", bucket)
		document.Text(answer.prefixTag(), answer.coded(query, query.Prefix))
		answer.paging(document, query, listing)
		document.Text("MaxKeys", strconv.Itoa(query.Most))
		answer.optional(document, "Delimiter", answer.coded(query, query.Delimiter))
		document.Text("IsTruncated", strconv.FormatBool(listing.Truncated))
		answer.optional(document, "EncodingType", answer.encoding(query))
		answer.objects(document, query, listing)
		answer.prefixes(document, query, listing)
	})
	return document.Finish()
}

func (answer ListAnswer) paging(document *XMLDocument, query ListQuery, listing Listing) {
	if query.VersionTwo {
		answer.versionTwo(document, query, listing)
		return
	}
	answer.versionOne(document, query, listing)
}

func (answer ListAnswer) versionTwo(document *XMLDocument, query ListQuery, listing Listing) {
	document.Text("KeyCount", strconv.Itoa(len(listing.Entries)))
	answer.optional(document, "ContinuationToken", query.Token)
	answer.optional(document, "StartAfter", answer.coded(query, query.StartAfter))
	next := KeyCode{}.Token(listing.LastKey())
	answer.optional(document, "NextContinuationToken", answer.when(listing.Truncated, next))
}

func (answer ListAnswer) versionOne(document *XMLDocument, query ListQuery, listing Listing) {
	document.Text("Marker", answer.coded(query, query.Marker))
	answer.optional(document, "NextMarker", answer.when(listing.Truncated, answer.coded(query, listing.LastKey())))
}

func (answer ListAnswer) objects(document *XMLDocument, query ListQuery, listing Listing) {
	for _, entry := range answer.only(listing.Entries, false) {
		answer.object(document, query, entry)
	}
}

func (answer ListAnswer) object(document *XMLDocument, query ListQuery, entry Entry) {
	document.Element("Contents", func() {
		document.Text("Key", answer.coded(query, entry.Key))
		document.Text("LastModified", IsoTime{}.Of(entry.Modified))
		document.Text("ETag", entry.ETag)
		document.Text("Size", strconv.FormatInt(entry.Size, 10))
		document.Text("StorageClass", "STANDARD")
	})
}

func (answer ListAnswer) prefixes(document *XMLDocument, query ListQuery, listing Listing) {
	for _, entry := range answer.only(listing.Entries, true) {
		answer.prefix(document, query, entry)
	}
}

func (answer ListAnswer) prefix(document *XMLDocument, query ListQuery, entry Entry) {
	document.Element("CommonPrefixes", func() {
		document.Text(answer.prefixTag(), answer.coded(query, entry.Key))
	})
}

func (ListAnswer) only(entries []Entry, folders bool) []Entry {
	return slices.DeleteFunc(slices.Clone(entries), func(entry Entry) bool {
		return entry.Folder != folders
	})
}

func (ListAnswer) optional(document *XMLDocument, tag string, value string) {
	if value != "" {
		document.Text(tag, value)
	}
}

func (ListAnswer) when(condition bool, value string) string {
	if !condition {
		return ""
	}
	return value
}

func (ListAnswer) encoding(query ListQuery) string {
	if !query.URLEncoded {
		return ""
	}
	return "url"
}

func (ListAnswer) coded(query ListQuery, text string) string {
	if !query.URLEncoded {
		return text
	}
	return KeyCode{}.URL(text)
}
