package s3_test

import (
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/s3"
	"wharf/testkit"
)

func TestAFileCanBeSentInParts(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/deep/big.bin", "Content-Type", "text/x-big", "X-Amz-Meta-From", "parts")
	first, second := strings.Repeat("a", 30), strings.Repeat("b", 20)
	set.expect(set.put("/demo/deep/big.bin?partNumber=2&uploadId="+id, second), http.StatusOK)
	got := set.put("/demo/deep/big.bin?partNumber=1&uploadId="+id, first)
	set.expect(got, http.StatusOK)
	testkit.NewCheck(t).Equal(etagOf(first), got.header.Get("Etag"))
	set.expect(set.put("/demo/deep/big.bin?partNumber=1&uploadId="+id, first), http.StatusOK)
	copied := set.put("/demo/deep/big.bin?partNumber=3&uploadId="+id, "", "X-Amz-Copy-Source", "demo/a%20b.txt", "X-Amz-Copy-Source-Range", "bytes=1-3")
	set.expect(copied, http.StatusOK, "<CopyPartResult", strings.Trim(etagOf("ell"), `"`))
	whole := set.put("/demo/deep/big.bin?partNumber=4&uploadId="+id, "", "X-Amz-Copy-Source", "demo/a%20b.txt")
	set.expect(whole, http.StatusOK, strings.Trim(etagOf("hello"), `"`))
	list := set.object("/demo/deep/big.bin?uploadId=" + id)
	set.expect(list, http.StatusOK, "<ListPartsResult", "<PartNumber>1</PartNumber>", "<Size>30</Size>", "<NextPartNumberMarker>4</NextPartNumberMarker>")
	uploads := set.bucket("/demo?uploads")
	set.expect(uploads, http.StatusOK, "<ListMultipartUploadsResult", "<Key>deep/big.bin</Key>", "<UploadId>"+id+"</UploadId>")
	body := completion("1", etagOf(first), "2", etagOf(second), "3", etagOf("ell"), "4", etagOf("hello"))
	done := set.post("/demo/deep/big.bin?uploadId="+id, body)
	set.expect(done, http.StatusOK, "<CompleteMultipartUploadResult", "<Location>/demo/deep/big.bin</Location>", "-4&quot;")
	testkit.NewCheck(t).Equal(first+second+"ellhello", set.text("deep/big.bin"))
	kept := set.head("/demo/deep/big.bin")
	testkit.NewCheck(t).True(strings.HasSuffix(kept.header.Get("Etag"), `-4"`))
	testkit.NewCheck(t).Equal("text/x-big", kept.header.Get("Content-Type"))
	testkit.NewCheck(t).Equal("parts", kept.header.Get("X-Amz-Meta-From"))
	testkit.NewCheck(t).True(!set.exists(".wharf/multipart/"+id) && len(set.leftovers()) == 0)
}

func TestAnEmptyListOfUploadsAndAPrefix(t *testing.T) {
	set := newRig(t)
	set.expect(set.bucket("/demo?uploads"), http.StatusOK, "<IsTruncated>false</IsTruncated>")
	set.started("/demo/in/one")
	set.started("/demo/in/one")
	set.started("/demo/out/two")
	listed := set.bucket("/demo?uploads&prefix=in%2F")
	set.expect(listed, http.StatusOK, "<Key>in/one</Key>")
	testkit.NewCheck(t).True(!strings.Contains(listed.body, "out/two") && strings.Count(listed.body, "<Upload>") == 2)
	limited := set.read(set.gateway.Bucket(set.limited("/demo?uploads")))
	set.expect(limited, http.StatusForbidden, "AccessDenied")
}

func TestAnAbortedUploadIsGone(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/gone.bin")
	set.expect(set.put("/demo/gone.bin?partNumber=1&uploadId="+id, "x"), http.StatusOK)
	set.expect(set.remove("/demo/gone.bin?uploadId="+id), http.StatusNoContent)
	set.expect(set.remove("/demo/gone.bin?uploadId="+id), http.StatusNotFound, "NoSuchUpload")
	testkit.NewCheck(t).True(!set.exists(".wharf/multipart/" + id))
}

func TestOldUploadsAreDropped(t *testing.T) {
	set := newRig(t)
	old := set.started("/demo/old.bin")
	store := s3.NewMultipartStore(set.folder)
	testkit.NewCheck(t).NoError(store.DropOld(time.Now().Add(6 * 24 * time.Hour)))
	testkit.NewCheck(t).True(set.exists(".wharf/multipart/" + old))
	testkit.NewCheck(t).NoError(store.DropOld(time.Now().Add(8 * 24 * time.Hour)))
	testkit.NewCheck(t).True(!set.exists(".wharf/multipart/" + old))
}

func TestAWrongPartRequestIsRefused(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/a.bin")
	part := func(target string) answer { return set.put("/demo/"+target, "x") }
	set.expect(part("a.bin?partNumber=0&uploadId="+id), http.StatusBadRequest, "Part number must be from 1 to 10000.")
	set.expect(part("a.bin?partNumber=10001&uploadId="+id), http.StatusBadRequest, "Part number must be from 1 to 10000.")
	set.expect(part("a.bin?partNumber=x&uploadId="+id), http.StatusBadRequest, "Part number must be a number.")
	set.expect(part("b.bin?partNumber=1&uploadId="+id), http.StatusNotFound, "NoSuchUpload")
	set.expect(part("a.bin?partNumber=1&uploadId=abc"), http.StatusNotFound, "NoSuchUpload")
	set.expect(part("a.bin?partNumber=1&uploadId="+strings.Repeat("0", 32)), http.StatusNotFound, "NoSuchUpload")
	set.expect(set.put("/demo/a.bin?partNumber=1&uploadId="+id, "x", "Content-Length", "9"), http.StatusBadRequest, "IncompleteBody")
	set.expect(set.put("/demo/a.bin?partNumber=1&uploadId="+id, "x", "Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg=="), http.StatusBadRequest, "BadDigest")
	set.expect(set.put("/demo/a.bin?partNumber=1&uploadId="+id, "x", "If-Match", "a"), http.StatusNotImplemented, "NotImplemented")
	set.expect(set.put("/demo/a.bin?partNumber=1&uploadId="+id, "", "X-Amz-Copy-Source", "demo/nope"), http.StatusNotFound, "NoSuchKey")
	set.expect(set.put("/demo/a.bin?partNumber=1&uploadId="+id, "", "X-Amz-Copy-Source", "demo/a%20b.txt", "X-Amz-Copy-Source-Range", "bytes=a-b"), http.StatusBadRequest, "bytes=first-last")
	set.expect(set.put("/demo/a.bin?partNumber=1&uploadId="+id, "", "X-Amz-Copy-Source", "demo/a%20b.txt", "X-Amz-Copy-Source-Range", "bytes=0-99"), http.StatusBadRequest, "past the end of the file")
	testkit.NewCheck(t).True(len(set.leftovers()) == 0)
}

func TestAWrongCompletionIsRefused(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/a.bin")
	set.expect(set.put("/demo/a.bin?partNumber=1&uploadId="+id, "one"), http.StatusOK)
	set.expect(set.put("/demo/a.bin?partNumber=2&uploadId="+id, "two"), http.StatusOK)
	finish := func(body string) answer { return set.post("/demo/a.bin?uploadId="+id, body) }
	set.expect(finish("<broken"), http.StatusBadRequest, "MalformedXML")
	set.expect(finish(completion()), http.StatusBadRequest, "InvalidPartOrder")
	set.expect(finish(completion("2", etagOf("two"), "1", etagOf("one"))), http.StatusBadRequest, "InvalidPartOrder")
	set.expect(finish(completion("1", etagOf("one"), "1", etagOf("one"))), http.StatusBadRequest, "InvalidPartOrder")
	set.expect(finish(completion("1", etagOf("two"))), http.StatusBadRequest, "InvalidPart")
	set.expect(finish(completion("3", etagOf("one"))), http.StatusBadRequest, "InvalidPart")
	set.expect(set.post("/demo/b.bin?uploadId="+id, completion("1", etagOf("one"))), http.StatusNotFound, "NoSuchUpload")
	set.expect(set.object("/demo/b.bin?uploadId="+id), http.StatusNotFound, "NoSuchUpload")
	set.expect(set.object("/demo/a.bin?uploadId=zz"), http.StatusNotFound, "NoSuchUpload")
	testkit.NewCheck(t).True(!set.exists("a.bin"))
	testkit.NewCheck(t).NoError(os.MkdirAll(filepath.Join(set.folder, "a.bin"), 0o700))
	set.expect(finish(completion("1", etagOf("one"))), http.StatusConflict, "XWharfNameInUse")
}

func TestAnUploadForAKeyThatCannotBeStoredIsNotStarted(t *testing.T) {
	set := newRig(t)
	set.expect(set.post("/demo/.wharf/x?uploads", ""), http.StatusBadRequest, "cannot be used on a drive")
	set.expect(set.post("/demo/x?uploads", "", "X-Amz-Meta-Big", strings.Repeat("a", 3000)), http.StatusBadRequest, "MetadataTooLarge")
}

func TestAListOfUploadsSkipsWhatIsNotAnUpload(t *testing.T) {
	set := newRig(t)
	set.write(".wharf/multipart/notanupload/upload.json", "{}")
	set.write(".wharf/multipart/"+strings.Repeat("a", 32)+"/upload.json", "{broken")
	listed := set.bucket("/demo?uploads")
	set.expect(listed, http.StatusOK)
	testkit.NewCheck(t).True(!strings.Contains(listed.body, "<Upload>"))
}
