package s3_test

import (
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"wharf/s3"
	"wharf/testkit"
)

func (set rig) lock(name string, mode os.FileMode) {
	path := filepath.Join(set.folder, name)
	set.forbid(path, mode)
}

func (set rig) forbid(path string, mode os.FileMode) {
	testkit.NewCheck(set.t).NoError(os.Chmod(path, mode))
	set.t.Cleanup(func() { _ = os.Chmod(path, 0o700) })
}

func (set rig) direct(folder string) s3.Visit {
	return s3.Visit{Place: s3.Place{Bucket: "demo", Folder: folder, Writable: true, Settings: set.config}}
}

func (set rig) failed(response *http.Response, err error) {
	testkit.NewCheck(set.t).True(err != nil && response == nil)
}

func TestAWriteThatTheDriveRefusesIsAnInternalError(t *testing.T) {
	set := newRig(t)
	set.write("locked/keep.txt", "x")
	set.lock("locked", 0o500)
	set.expect(set.put("/demo/locked/new.txt", "x"), http.StatusInternalServerError, "InternalError")
	set.expect(set.remove("/demo/locked/keep.txt"), http.StatusInternalServerError, "InternalError")
	set.expect(set.put("/demo/locked/sub/", ""), http.StatusInternalServerError, "InternalError")
	set.lock("locked", 0o000)
	set.expect(set.put("/demo/locked/inside/a", "x"), http.StatusInternalServerError, "InternalError")
	set.expect(set.remove("/demo/locked/keep.txt"), http.StatusInternalServerError, "InternalError")
}

func TestASourceThatCannotBeOpenedIsAnInternalError(t *testing.T) {
	set := newRig(t)
	set.lock("a b.txt", 0o000)
	set.expect(set.put("/demo/to.txt", "", "X-Amz-Copy-Source", "demo/a%20b.txt"), http.StatusInternalServerError, "InternalError")
	id := set.started("/demo/p.bin")
	set.expect(set.put("/demo/p.bin?partNumber=1&uploadId="+id, "", "X-Amz-Copy-Source", "demo/a%20b.txt"), http.StatusInternalServerError, "InternalError")
}

func TestARecordThatCannotBeShelvedOrUploadsThatCannotBeKeptFail(t *testing.T) {
	set := newRig(t)
	set.write(".wharf", "a file where the folder must be")
	set.expect(set.post("/demo/p.bin?uploads", ""), http.StatusInternalServerError, "InternalError")
}

func TestAPlaceThatIsGoneFailsEveryWrite(t *testing.T) {
	set := newRig(t)
	gone := set.direct(filepath.Join(set.drive, "nowhere"))
	request := set.asked(http.MethodPut, "/demo/a.txt", "x")
	part := set.asked(http.MethodPut, "/demo/a.txt?partNumber=1&uploadId="+strings.Repeat("0", 32), "x")
	set.failed(s3.NewObjectPutter(gone).Put(request, "a.txt", set.bodyFile("x")))
	set.failed(s3.NewObjectPutter(gone).Put(set.asked(http.MethodPut, "/demo/d/", ""), "d/", set.bodyFile("")))
	set.failed(s3.NewObjectWrites(gone).Delete(set.asked(http.MethodDelete, "/demo/a.txt", ""), "a.txt"))
	set.failed(s3.NewMultipartHandler(gone).Start(set.asked(http.MethodPost, "/demo/a.txt?uploads", ""), "a.txt"))
	set.failed(s3.NewMultipartHandler(gone).Part(part, "a.txt", set.bodyFile("x")))
	set.failed(s3.NewUploadLists(gone.Place).Uploads(""))
	set.failed(s3.NewUploadLists(gone.Place).Parts("a.txt", "0"))
}

func TestABodyFileThatIsGoneFailsTheWrite(t *testing.T) {
	set := newRig(t)
	visit := set.direct(set.folder)
	missing := filepath.Join(set.drive, "no-body")
	set.failed(s3.NewObjectPutter(visit).Put(set.asked(http.MethodPut, "/demo/a.txt", "x"), "a.txt", missing))
	set.failed(s3.NewObjectPutter(visit).Put(set.asked(http.MethodPut, "/demo/d/", ""), "d/", missing))
	id := set.started("/demo/p.bin")
	part := set.asked(http.MethodPut, "/demo/p.bin?partNumber=1&uploadId="+id, "x")
	set.failed(s3.NewMultipartHandler(visit).Part(part, "p.bin", missing))
	finish := set.asked(http.MethodPost, "/demo/p.bin?uploadId="+id, "")
	set.failed(s3.NewMultipartHandler(visit).Complete(finish, "p.bin", missing))
}

func TestAStreamThatIsBrokenFailsAFolderAndACompletion(t *testing.T) {
	set := newRig(t)
	streamed := []string{"X-Amz-Content-Sha256", "STREAMING-UNSIGNED-PAYLOAD-TRAILER", "X-Amz-Decoded-Content-Length", "1"}
	set.expect(set.put("/demo/d/", "zz\r\n", streamed...), http.StatusBadRequest, "IncompleteBody")
	id := set.started("/demo/p.bin")
	set.expect(set.post("/demo/p.bin?uploadId="+id, "zz\r\n", streamed...), http.StatusBadRequest, "IncompleteBody")
	set.expect(set.put("/demo/a%20b.txt/.DS_Store/", ""), http.StatusBadRequest, "cannot be used on a drive")
}

func TestAWriteKeyWithAPrefixStaysInIt(t *testing.T) {
	set := newRig(t)
	set.apps(`{"apps":[{"name":"demo","drive":"DRIVE","access_key":"AK","secret_key":"SK","allow":["127.0.0.1"],"keys":[{"name":"writer","access_key":"WK","secret_key":"WS","prefix":"sub/","read_only":false}]}]}`)
	writer := func(method string, target string, body string, pairs ...string) *http.Request {
		return set.signAll(set.headed(method, target, body, pairs...), "WK", "WS")
	}
	copied := writer(http.MethodPut, "/demo/sub/c.txt", "", "X-Amz-Copy-Source", "demo/a%20b.txt")
	set.expect(set.read(set.gateway.Put(copied, set.bodyFile(""))), http.StatusForbidden, "AccessDenied")
	body := "<Delete><Object><Key>a b.txt</Key></Object><Object><Key>sub/b.txt</Key></Object></Delete>"
	many := writer(http.MethodPost, "/demo?delete&prefix=sub%2F", body)
	many.Body = io.NopCloser(strings.NewReader(body))
	set.expect(set.read(set.gateway.WriteBucket(many)), http.StatusOK, "<Error><Key>a b.txt</Key><Code>AccessDenied</Code>", "<Deleted><Key>sub/b.txt</Key></Deleted>")
	testkit.NewCheck(t).True(set.exists("a b.txt") && !set.exists("sub/b.txt"))
}

func TestAWrongLastSignatureOfAStreamIsRefused(t *testing.T) {
	scope := s3.Scope{AccessKey: "AK", Date: "20130524", Region: "us-east-1"}
	signer := s3.NewChunkSigner(s3.NewSigningKey("SK", scope), s3.Claim{Scope: scope})
	reader := s3.NewChunkedReader(strings.NewReader("0;chunk-signature=00\r\n\r\n"), signer)
	_, err := reader.Read(make([]byte, 1))
	testkit.NewCheck(t).True(err != nil && err != io.EOF)
}

func TestAHoldThatVanishedIsReported(t *testing.T) {
	book := s3.NewRoomBook(t.TempDir(), t.TempDir())
	hold, err := book.Reserve(1, 10)
	testkit.NewCheck(t).NoError(err)
	held, _ := filepath.Glob(filepath.Join(t.TempDir(), "hold-*"))
	testkit.NewCheck(t).True(len(held) == 0)
	hold.Release(false)
	hold.Release(false)
}

func TestSpaceThatCannotBeReadOrHeldStopsTheWrite(t *testing.T) {
	for _, mode := range []os.FileMode{0o300, 0o500} {
		set := newRig(t)
		set.limits("null", "100")
		testkit.NewCheck(t).NoError(os.MkdirAll(set.state(), 0o700))
		testkit.NewCheck(t).NoError(os.WriteFile(set.state("lock"), nil, 0o600))
		set.forbid(set.state(), mode)
		set.expect(set.put("/demo/a.txt", "x"), http.StatusInternalServerError, "InternalError")
	}
}

func TestAHoldThatCannotBeReadCountsNothing(t *testing.T) {
	set := newRig(t)
	set.limits("null", "100")
	testkit.NewCheck(t).NoError(os.MkdirAll(set.state(), 0o700))
	testkit.NewCheck(t).NoError(os.WriteFile(set.state("hold-hidden"), []byte("999"), 0o000))
	set.expect(set.put("/demo/a.txt", "x"), http.StatusOK)
}

func (set rig) part(id string, number int, text string) {
	set.expect(set.put("/demo/p.bin?partNumber="+strconv.Itoa(number)+"&uploadId="+id, text), http.StatusOK)
}

func (set rig) upload(id string, name string) string {
	return filepath.Join(set.folder, ".wharf", "multipart", id, name)
}

func TestAnUploadWhoseFilesAreBrokenFails(t *testing.T) {
	set := newRig(t)
	store := s3.NewMultipartStore(set.folder)
	check := testkit.NewCheck(t)
	id := set.started("/demo/p.bin")
	set.part(id, 1, "one")
	set.part(id, 2, "two")
	check.NoError(os.WriteFile(set.upload(id, "x.part"), nil, 0o600))
	parts, err := store.Parts(id)
	check.NoError(err)
	check.True(len(parts) == 2)
	body := completion("1", etagOf("one"), "2", etagOf("two"))
	finish := func() answer { return set.post("/demo/p.bin?uploadId="+id, body) }
	check.NoError(os.Mkdir(set.upload(id, "00003.part"), 0o700))
	set.expect(set.put("/demo/p.bin?partNumber=3&uploadId="+id, "x"), http.StatusInternalServerError, "InternalError")
	check.NoError(os.Rename(set.upload(id, "00002.part"), set.upload(id, "moved")))
	set.expect(finish(), http.StatusInternalServerError, "InternalError")
	check.NoError(os.Rename(set.upload(id, "object"), set.upload(id, "00001.part")))
	check.NoError(os.Rename(set.upload(id, "moved"), set.upload(id, "00002.part")))
	check.NoError(os.Chmod(set.upload(id, "00001.part"), 0o400))
	set.expect(finish(), http.StatusInternalServerError, "InternalError")
	check.NoError(os.Chmod(set.upload(id, "object"), 0o600))
	check.NoError(os.Remove(set.upload(id, "object")))
	set.expect(finish(), http.StatusInternalServerError, "InternalError")
}

func TestAnUploadThatCannotBeListedOrRemovedFails(t *testing.T) {
	set := newRig(t)
	store := s3.NewMultipartStore(set.folder)
	check := testkit.NewCheck(t)
	id := set.started("/demo/p.bin")
	set.part(id, 1, "one")
	set.forbid(set.upload(id, ""), 0o300)
	set.expect(set.object("/demo/p.bin?uploadId="+id), http.StatusInternalServerError, "InternalError")
	set.expect(set.put("/demo/p.bin?partNumber=2&uploadId="+id, "x"), http.StatusInternalServerError, "InternalError")
	set.expect(set.post("/demo/p.bin?uploadId="+id, completion("1", etagOf("one"))), http.StatusInternalServerError, "InternalError")
	_, err := store.Info("zz")
	check.True(err != nil)
	_, err = store.Parts("zz")
	check.True(err != nil)
	_, err = store.SavePart("zz", 1, strings.NewReader(""), s3.PutDetails{})
	check.True(err != nil)
	_, err = store.Complete("zz", nil)
	check.True(err != nil)
	check.True(store.Abort("zz") != nil)
}

func TestAnUploadWithABadKeyCannotBeCompleted(t *testing.T) {
	set := newRig(t)
	store := s3.NewMultipartStore(set.folder)
	check := testkit.NewCheck(t)
	id := set.started("/demo/p.bin")
	set.part(id, 1, "one")
	check.NoError(os.WriteFile(set.upload(id, "upload.json"), []byte(`{"key":".wharf/x"}`), 0o600))
	_, err := store.Complete(id, []s3.CompletePart{{Number: 1, ETag: etagOf("one")}})
	check.True(err != nil)
}

func TestAnUploadIntoATakenPlaceFails(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/a%20b.txt/x")
	set.expect(set.put("/demo/a%20b.txt/x?partNumber=1&uploadId="+id, "one"), http.StatusOK)
	set.expect(set.post("/demo/a%20b.txt/x?uploadId="+id, completion("1", etagOf("one"))), http.StatusConflict, "XWharfNameInUse")
}

func TestACompletionThatIsNowTooLargeIsRefused(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/p.bin")
	set.part(id, 1, "one")
	set.limits("2", "null")
	set.expect(set.post("/demo/p.bin?uploadId="+id, completion("1", etagOf("one"))), http.StatusBadRequest, "EntityTooLarge")
}

func TestAWorkFolderThatCannotBeWrittenFailsAPart(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/p.bin")
	set.forbid(set.upload(id, ""), 0o500)
	set.expect(set.put("/demo/p.bin?partNumber=1&uploadId="+id, "x"), http.StatusInternalServerError, "InternalError")
}

func TestAnUploadCannotBeFinishedOrDroppedWhenReadOnly(t *testing.T) {
	set := newRig(t)
	id := set.started("/demo/p.bin")
	set.part(id, 1, "one")
	set.settings(`{"shared_drives":[{"path":"DRIVE","access":"read-only"}]}`)
	set.expect(set.post("/demo/p.bin?uploadId="+id, completion("1", etagOf("one"))), http.StatusForbidden, "AccessDenied")
	set.expect(set.remove("/demo/p.bin?uploadId="+id), http.StatusForbidden, "AccessDenied")
}
