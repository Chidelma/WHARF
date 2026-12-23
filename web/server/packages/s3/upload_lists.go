package s3

import (
	"net/http"
	"slices"
	"strconv"
	"strings"
	"time"

	"wharf/changes"
)

type UploadLists struct {
	place Place
}

func (UploadLists) most() string {
	return "1000"
}

func NewUploadLists(place Place) UploadLists {
	return UploadLists{place: place}
}

func (lists UploadLists) Uploads(prefix string) (*http.Response, error) {
	store, err := lists.store()
	if err != nil {
		return nil, err
	}
	err = lists.place.CheckKey(prefix)
	if err != nil {
		return nil, err
	}
	return Replies{}.XML(http.StatusOK, lists.uploadsXML(prefix, lists.inside(store.Uploads(), prefix))), nil
}

func (lists UploadLists) Parts(key string, id string) (*http.Response, error) {
	store, err := lists.store()
	if err != nil {
		return nil, err
	}
	info, err := store.Info(id)
	if err != nil {
		return nil, err
	}
	err = Verdict{}.Refuse(info.Key != key, Faults{}.NoSuchUpload())
	if err != nil {
		return nil, err
	}
	parts, err := store.Parts(id)
	if err != nil {
		return nil, err
	}
	return Replies{}.XML(http.StatusOK, lists.partsXML(key, id, parts)), nil
}

func (lists UploadLists) store() (MultipartStore, error) {
	root, err := changes.OpenDriveRoot(lists.place.Folder)
	if err != nil {
		return MultipartStore{}, err
	}
	return NewMultipartStore(root.Real()), nil
}

func (UploadLists) storageClass() string {
	return "STANDARD"
}

func (UploadLists) started(upload ListedUpload) time.Time {
	return time.Unix(upload.Info.Started, 0)
}

func (UploadLists) last(parts []SavedPart) int {
	number := 0
	for _, part := range parts {
		number = part.Number
	}
	return number
}

func (UploadLists) inside(uploads []ListedUpload, prefix string) []ListedUpload {
	return slices.DeleteFunc(uploads, func(upload ListedUpload) bool {
		return !strings.HasPrefix(upload.Info.Key, prefix)
	})
}

func (lists UploadLists) uploadsXML(prefix string, uploads []ListedUpload) string {
	document := NewXMLDocument()
	document.Root("ListMultipartUploadsResult", func() {
		lists.fields(document, []QueryPair{
			{Name: "Bucket", Value: lists.place.Bucket},
			{Name: "KeyMarker", Value: ""},
			{Name: "UploadIdMarker", Value: ""},
			{Name: "NextKeyMarker", Value: ""},
			{Name: "NextUploadIdMarker", Value: ""},
			{Name: "Prefix", Value: prefix},
			{Name: "MaxUploads", Value: lists.most()},
			{Name: "IsTruncated", Value: strconv.FormatBool(false)},
		})
		lists.writeUploads(document, uploads)
	})
	return document.Finish()
}

func (lists UploadLists) writeUploads(document *XMLDocument, uploads []ListedUpload) {
	for _, upload := range uploads {
		lists.writeUpload(document, upload)
	}
}

func (lists UploadLists) writeUpload(document *XMLDocument, upload ListedUpload) {
	document.Element("Upload", func() {
		lists.fields(document, []QueryPair{
			{Name: "Key", Value: upload.Info.Key},
			{Name: "UploadId", Value: upload.ID},
			{Name: "Initiated", Value: IsoTime{}.Of(lists.started(upload))},
			{Name: "StorageClass", Value: lists.storageClass()},
		})
	})
}

func (lists UploadLists) partsXML(key string, id string, parts []SavedPart) string {
	document := NewXMLDocument()
	document.Root("ListPartsResult", func() {
		lists.fields(document, []QueryPair{
			{Name: "Bucket", Value: lists.place.Bucket},
			{Name: "Key", Value: key},
			{Name: "UploadId", Value: id},
			{Name: "PartNumberMarker", Value: "0"},
			{Name: "NextPartNumberMarker", Value: strconv.Itoa(lists.last(parts))},
			{Name: "MaxParts", Value: lists.most()},
			{Name: "IsTruncated", Value: strconv.FormatBool(false)},
			{Name: "StorageClass", Value: lists.storageClass()},
		})
		lists.writeParts(document, parts)
	})
	return document.Finish()
}

func (lists UploadLists) writeParts(document *XMLDocument, parts []SavedPart) {
	for _, part := range parts {
		lists.writePart(document, part)
	}
}

func (lists UploadLists) writePart(document *XMLDocument, part SavedPart) {
	document.Element("Part", func() {
		lists.fields(document, []QueryPair{
			{Name: "PartNumber", Value: strconv.Itoa(part.Number)},
			{Name: "LastModified", Value: IsoTime{}.Of(part.Modified)},
			{Name: "ETag", Value: part.ETag},
			{Name: "Size", Value: strconv.FormatInt(part.Size, 10)},
		})
	})
}

func (UploadLists) fields(document *XMLDocument, fields []QueryPair) {
	for _, field := range fields {
		document.Text(field.Name, field.Value)
	}
}
