package s3_test

import (
	"crypto/md5"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/testkit"
)

func TestAFileIsStoredWithItsDetails(t *testing.T) {
	set := newRig(t)
	got := set.put("/demo/new/deep/note.txt", "hello there", "Content-Type", "text/x-demo", "X-Amz-Meta-Color", "red", "Content-Encoding", "gzip", "Cache-Control", "no-cache")
	set.expect(got, http.StatusOK)
	testkit.NewCheck(t).Equal(etagOf("hello there"), got.header.Get("Etag"))
	testkit.NewCheck(t).Equal("hello there", set.text("new/deep/note.txt"))
	kept := set.head("/demo/new/deep/note.txt")
	testkit.NewCheck(t).Equal(etagOf("hello there"), kept.header.Get("Etag"))
	testkit.NewCheck(t).Equal("text/x-demo", kept.header.Get("Content-Type"))
	testkit.NewCheck(t).Equal("red", kept.header.Get("X-Amz-Meta-Color"))
	testkit.NewCheck(t).Equal("gzip", kept.header.Get("Content-Encoding"))
	testkit.NewCheck(t).Equal("no-cache", kept.header.Get("Cache-Control"))
	testkit.NewCheck(t).True(len(set.leftovers()) == 0)
	replaced := set.put("/demo/new/deep/note.txt", "shorter")
	set.expect(replaced, http.StatusOK)
	testkit.NewCheck(t).Equal(etagOf("shorter"), set.head("/demo/new/deep/note.txt").header.Get("Etag"))
}

func TestAKeyThatEndsWithASlashMakesAFolder(t *testing.T) {
	set := newRig(t)
	got := set.put("/demo/empty/inside/", "")
	set.expect(got, http.StatusOK)
	testkit.NewCheck(t).Equal(etagOf(""), got.header.Get("Etag"))
	testkit.NewCheck(t).True(set.exists("empty/inside"))
	set.expect(set.put("/demo/full/", "no"), http.StatusBadRequest, "A key that ends with / names a folder and must have no content.")
}

func TestKeyNamesThatADriveCannotHoldAreRefused(t *testing.T) {
	set := newRig(t)
	for _, key := range []string{".wharf/x", "a/.wharf-trash/x", "a/.DS_Store", "a/./b", "a/../b", "a//b", "/lead"} {
		set.expect(set.put("/demo/"+key, "x"), http.StatusBadRequest, "This key holds a name that cannot be used on a drive.")
	}
}

func TestANameThatIsTakenCannotBeWritten(t *testing.T) {
	set := newRig(t)
	set.expect(set.put("/demo/sub", "x"), http.StatusConflict, "XWharfNameInUse", "A folder or link already has this key")
	set.expect(set.put("/demo/a%20b.txt/child", "x"), http.StatusConflict, "A file or link is in the place of a folder in this key.")
	set.expect(set.put("/demo/a%20b.txt/", ""), http.StatusConflict, "XWharfNameInUse")
	testkit.NewCheck(t).NoError(os.Symlink(filepath.Join(set.folder, "sub"), filepath.Join(set.folder, "link")))
	set.expect(set.put("/demo/link", "x"), http.StatusConflict, "XWharfNameInUse")
	set.expect(set.put("/demo/link/child", "x"), http.StatusConflict, "XWharfNameInUse")
	testkit.NewCheck(t).True(len(set.leftovers()) == 0)
}

func TestHeadersThatCannotBeHonoredAreRefused(t *testing.T) {
	set := newRig(t)
	for _, name := range []string{"If-Match", "If-None-Match", "X-Amz-Server-Side-Encryption-Customer-Algorithm"} {
		set.expect(set.put("/demo/n.txt", "x", name, "*"), http.StatusNotImplemented, "<Code>NotImplemented</Code>")
	}
	for _, query := range []string{"acl", "tagging", "legal-hold", "retention", "torrent", "attributes"} {
		set.expect(set.put("/demo/n.txt?"+query, "x"), http.StatusNotImplemented, "<Code>NotImplemented</Code>")
	}
	set.expect(set.put("/demo/n.txt", "x", "X-Amz-Meta-Big", strings.Repeat("a", 3000)), http.StatusBadRequest, "MetadataTooLarge")
	testkit.NewCheck(t).True(!set.exists("n.txt"))
}

func TestTheBodyMustMatchItsChecksums(t *testing.T) {
	set := newRig(t)
	digest := md5.Sum([]byte("right"))
	set.expect(set.put("/demo/a.txt", "right", "Content-MD5", base64.StdEncoding.EncodeToString(digest[:])), http.StatusOK)
	set.expect(set.put("/demo/b.txt", "wrong", "Content-MD5", base64.StdEncoding.EncodeToString(digest[:])), http.StatusBadRequest, "BadDigest")
	set.expect(set.put("/demo/c.txt", "wrong", "Content-MD5", "%%%"), http.StatusBadRequest, "Content-MD5 is not valid.")
	hashed := sha256.Sum256([]byte("right"))
	set.expect(set.put("/demo/d.txt", "right", "X-Amz-Content-Sha256", hex.EncodeToString(hashed[:])), http.StatusOK)
	set.expect(set.put("/demo/e.txt", "wrong", "X-Amz-Content-Sha256", hex.EncodeToString(hashed[:])), http.StatusBadRequest, "XAmzContentSHA256Mismatch")
	testkit.NewCheck(t).True(!set.exists("b.txt") && !set.exists("e.txt") && len(set.leftovers()) == 0)
}

func TestTheBodyMustBeAsLongAsItSays(t *testing.T) {
	set := newRig(t)
	set.expect(set.put("/demo/a.txt", "four", "Content-Length", "9"), http.StatusBadRequest, "IncompleteBody")
	set.expect(set.put("/demo/b.txt", "eleven bytes", "Content-Length", "3"), http.StatusBadRequest, "IncompleteBody")
	testkit.NewCheck(t).True(!set.exists("a.txt") && !set.exists("b.txt"))
}

func TestAReadOnlyKeyOrDriveCannotWrite(t *testing.T) {
	set := newRig(t)
	request := set.signAll(set.headed(http.MethodPut, "/demo/sub/no.txt", "x"), "LK", "LS")
	set.expect(set.read(set.gateway.Put(request, set.bodyFile("x"))), http.StatusForbidden, "AccessDenied")
	remove := set.signAll(set.headed(http.MethodDelete, "/demo/sub/b.txt", ""), "LK", "LS")
	set.expect(set.read(set.gateway.Delete(remove)), http.StatusForbidden, "AccessDenied")
	set.settings(`{"shared_drives":[{"path":"DRIVE","access":"read-only"}]}`)
	set.expect(set.put("/demo/no.txt", "x"), http.StatusForbidden, "AccessDenied")
	set.expect(set.remove("/demo/a%20b.txt"), http.StatusForbidden, "AccessDenied")
	set.expect(set.post("/demo/big?uploads", ""), http.StatusForbidden, "AccessDenied")
	testkit.NewCheck(t).True(set.exists("a b.txt") && set.exists("sub/b.txt") && !set.exists("no.txt"))
}

func TestAWriteOutsideTheKeysFolderOrBucketIsRefused(t *testing.T) {
	set := newRig(t)
	set.expect(set.put("/other/x", "x"), http.StatusForbidden, "AccessDenied")
	request := set.signAll(set.headed(http.MethodPut, "/demo/elsewhere.txt", "x"), "LK", "LS")
	set.expect(set.read(set.gateway.Put(request, set.bodyFile("x"))), http.StatusForbidden, "AccessDenied")
}

func TestACopyTakesTheFileAndItsDetails(t *testing.T) {
	set := newRig(t)
	set.expect(set.put("/demo/source.txt", "copy me", "X-Amz-Meta-Color", "red", "Content-Type", "text/x-a"), http.StatusOK)
	got := set.put("/demo/copies/one.txt", "", "X-Amz-Copy-Source", "demo/source.txt")
	set.expect(got, http.StatusOK, "<CopyObjectResult", strings.Trim(etagOf("copy me"), `"`), "<LastModified>")
	kept := set.head("/demo/copies/one.txt")
	testkit.NewCheck(t).Equal("red", kept.header.Get("X-Amz-Meta-Color"))
	testkit.NewCheck(t).Equal("text/x-a", kept.header.Get("Content-Type"))
	replaced := set.put("/demo/copies/two.txt", "", "X-Amz-Copy-Source", "/demo/source.txt?versionId=1", "X-Amz-Metadata-Directive", "replace", "X-Amz-Meta-New", "yes")
	set.expect(replaced, http.StatusOK)
	other := set.head("/demo/copies/two.txt")
	testkit.NewCheck(t).Equal("yes", other.header.Get("X-Amz-Meta-New"))
	testkit.NewCheck(t).Equal("", other.header.Get("X-Amz-Meta-Color"))
	set.write("with space.txt", "spaced")
	set.expect(set.put("/demo/copies/three.txt", "", "X-Amz-Copy-Source", "demo/with%20space.txt"), http.StatusOK)
	testkit.NewCheck(t).Equal("spaced", set.text("copies/three.txt"))
}

func TestACopyOntoItselfNeedsNewDetails(t *testing.T) {
	set := newRig(t)
	set.expect(set.put("/demo/self.txt", "same", "X-Amz-Meta-Old", "1"), http.StatusOK)
	set.expect(set.put("/demo/self.txt", "", "X-Amz-Copy-Source", "demo/self.txt"), http.StatusBadRequest, "copies an object to itself")
	set.expect(set.put("/demo/self.txt", "", "X-Amz-Copy-Source", "demo/self.txt", "X-Amz-Metadata-Directive", "REPLACE", "X-Amz-Meta-New", "2"), http.StatusOK)
	kept := set.head("/demo/self.txt")
	testkit.NewCheck(t).Equal("2", kept.header.Get("X-Amz-Meta-New"))
	testkit.NewCheck(t).Equal("", kept.header.Get("X-Amz-Meta-Old"))
	testkit.NewCheck(t).Equal("same", set.text("self.txt"))
}

func TestACopyThatCannotWorkIsRefused(t *testing.T) {
	set := newRig(t)
	cases := []struct {
		source string
		status int
		part   string
	}{
		{"demo/nope", http.StatusNotFound, "NoSuchKey"},
		{"demo/sub", http.StatusNotFound, "NoSuchKey"},
		{"demo/.DS_Store", http.StatusNotFound, "NoSuchKey"},
		{"other/a.txt", http.StatusForbidden, "AccessDenied"},
		{"nobucket", http.StatusBadRequest, "The copy source must be bucket/key."},
		{"?versionId=3", http.StatusBadRequest, "The copy source is missing."},
	}
	for _, one := range cases {
		set.expect(set.put("/demo/to.txt", "", "X-Amz-Copy-Source", one.source), one.status, one.part)
	}
	limited := set.signAll(set.headed(http.MethodPut, "/demo/sub/from.txt", "", "X-Amz-Copy-Source", "demo/a%20b.txt"), "LK", "LS")
	set.expect(set.read(set.gateway.Put(limited, set.bodyFile(""))), http.StatusForbidden, "AccessDenied")
	set.expect(set.put("/demo/to.txt", "", "X-Amz-Copy-Source", "demo/a%20b.txt", "If-Match", "x"), http.StatusNotImplemented, "NotImplemented")
	set.expect(set.put("/demo/a%20b.txt/x", "", "X-Amz-Copy-Source", "demo/a%20b.txt"), http.StatusConflict, "XWharfNameInUse")
}

func TestADeleteRemovesTheFileAndEmptyFolders(t *testing.T) {
	set := newRig(t)
	set.expect(set.put("/demo/x/y/z.txt", "z"), http.StatusOK)
	set.expect(set.remove("/demo/x/y/z.txt"), http.StatusNoContent)
	testkit.NewCheck(t).True(!set.exists("x"))
	for _, key := range []string{"x/y/z.txt", "nope", "a%20b.txt/", "a%20b.txt/child", ".wharf/x", "a/./b", "sub/", "missing/"} {
		set.expect(set.remove("/demo/"+key), http.StatusNoContent)
	}
	testkit.NewCheck(t).True(set.exists("a b.txt") && set.exists("sub/b.txt"))
	testkit.NewCheck(t).NoError(os.MkdirAll(filepath.Join(set.folder, "gone"), 0o700))
	set.expect(set.remove("/demo/gone/"), http.StatusNoContent)
	testkit.NewCheck(t).True(!set.exists("gone"))
	set.expect(set.remove("/demo/a%20b.txt?acl"), http.StatusNotImplemented, "NotImplemented")
}

func TestADeleteOfALinkOrFolderKeepsIt(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.Symlink(filepath.Join(set.folder, "sub"), filepath.Join(set.folder, "link")))
	set.expect(set.remove("/demo/link"), http.StatusNoContent)
	set.expect(set.remove("/demo/sub"), http.StatusNoContent)
	testkit.NewCheck(t).True(set.exists("link") && set.exists("sub/b.txt"))
}

func TestABucketDeletesManyFilesAtOnce(t *testing.T) {
	set := newRig(t)
	set.write("one.txt", "1")
	set.write("two.txt", "2")
	body := "<Delete><Object><Key>one.txt</Key></Object><Object><Key>two.txt</Key></Object><Object><Key>gone</Key></Object></Delete>"
	got := set.toBucket(http.MethodPost, "/demo?delete", body)
	set.expect(got, http.StatusOK, "<DeleteResult", "<Deleted><Key>one.txt</Key></Deleted>", "<Deleted><Key>gone</Key></Deleted>")
	testkit.NewCheck(t).True(!set.exists("one.txt") && !set.exists("two.txt"))
	set.write("three.txt", "3")
	quiet := set.toBucket(http.MethodPost, "/demo?delete", "<Delete><Quiet>true</Quiet><Object><Key>three.txt</Key></Object></Delete>")
	set.expect(quiet, http.StatusOK)
	testkit.NewCheck(t).True(!strings.Contains(quiet.body, "<Deleted>") && !set.exists("three.txt"))
}

func TestADeleteOfManyReportsEachRefusedKey(t *testing.T) {
	set := newRig(t)
	body := "<Delete><Object><Key>a b.txt</Key></Object><Object><Key>sub/b.txt</Key></Object></Delete>"
	request := set.signAll(set.headed(http.MethodPost, "/demo?delete&prefix=sub%2F", body), "AK", "SK")
	request.Body = http.NoBody
	set.expect(set.read(set.gateway.WriteBucket(request)), http.StatusBadRequest, "MalformedXML")
	set.expect(set.toBucket(http.MethodPost, "/demo?delete", "<Delete><broken"), http.StatusBadRequest, "MalformedXML")
	many := "<Delete>" + strings.Repeat("<Object><Key>a</Key></Object>", 1001) + "</Delete>"
	set.expect(set.toBucket(http.MethodPost, "/demo?delete", many), http.StatusBadRequest, "MalformedXML")
	set.expect(set.toBucket(http.MethodPost, "/demo?delete", strings.Repeat(" ", 2*1024*1024+1)), http.StatusBadRequest, "MalformedXML")
	set.settings(`{"shared_drives":[{"path":"DRIVE","access":"read-only"}]}`)
	set.expect(set.toBucket(http.MethodPost, "/demo?delete", body), http.StatusForbidden, "AccessDenied")
	testkit.NewCheck(t).True(set.exists("a b.txt") && set.exists("sub/b.txt"))
}

func TestTheBucketItselfCannotBeMadeOrRemoved(t *testing.T) {
	set := newRig(t)
	set.expect(set.toBucket(http.MethodPut, "/demo", ""), http.StatusConflict, "BucketAlreadyOwnedByYou")
	set.expect(set.toBucket(http.MethodPut, "/other", ""), http.StatusForbidden, "AccessDenied")
	set.expect(set.toBucket(http.MethodDelete, "/demo", ""), http.StatusNotImplemented, "NotImplemented")
	set.expect(set.toBucket(http.MethodPost, "/demo", ""), http.StatusNotImplemented, "NotImplemented")
	set.expect(set.post("/demo/a%20b.txt", ""), http.StatusNotImplemented, "NotImplemented")
}

func TestAWriteWithoutSettingsIsAnInternalError(t *testing.T) {
	set := newRig(t)
	put := set.asked(http.MethodPut, "/demo/x", "")
	t.Setenv("WHARF_CONFIG", "")
	set.expect(set.read(set.gateway.Put(put, set.bodyFile(""))), http.StatusInternalServerError, "WHARF_CONFIG")
	set.expect(set.read(set.gateway.WriteBucket(set.asked(http.MethodPut, "/demo", ""))), http.StatusInternalServerError, "WHARF_CONFIG")
}

func TestTheKeyOfARequestIsKnownByItsRealMethod(t *testing.T) {
	set := newRig(t)
	request := set.asked(http.MethodDelete, "/demo/x", "")
	request.Method = http.MethodGet
	request.Header.Set("Yckr-Request-Method", http.MethodDelete)
	who := set.gateway.KeyHolder(request)
	testkit.NewCheck(t).True(who.Key && who.Name == "demo")
	testkit.NewCheck(t).Equal("S3Key", who.Roles()[0])
	wrong := set.asked(http.MethodDelete, "/demo/x", "")
	wrong.Method = http.MethodGet
	testkit.NewCheck(t).True(!set.gateway.KeyHolder(wrong).Known())
	other := set.signAll(set.headed(http.MethodPut, "/demo/x", ""), "AK", "nope")
	testkit.NewCheck(t).True(!set.gateway.KeyHolder(other).Known())
	away := set.asked(http.MethodPut, "/demo/x", "")
	away.Header.Set("X-Forwarded-For", "203.0.113.5")
	testkit.NewCheck(t).True(!set.gateway.KeyHolder(away).Known())
	signed := set.asked(http.MethodPut, "/demo/x", "")
	t.Setenv("WHARF_CONFIG", "")
	testkit.NewCheck(t).True(!set.gateway.KeyHolder(signed).Known())
}
