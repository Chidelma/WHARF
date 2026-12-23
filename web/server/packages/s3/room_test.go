package s3_test

import (
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"syscall"
	"testing"
	"time"

	"wharf/s3"
	"wharf/testkit"
)

func (set rig) limits(file string, space string) {
	set.apps(`{"apps":[{"name":"demo","drive":"DRIVE","access_key":"AK","secret_key":"SK","allow":["127.0.0.1"],"file_bytes":` + file + `,"space_bytes":` + space + `}]}`)
}

func TestAFileCannotBeLargerThanTheAppAllows(t *testing.T) {
	set := newRig(t)
	set.limits("10", "null")
	set.expect(set.put("/demo/small.txt", "short"), http.StatusOK)
	set.expect(set.put("/demo/big.txt", "this is far too long"), http.StatusBadRequest, "EntityTooLarge", "The largest file allowed here is")
	id := set.started("/demo/parts.bin")
	set.expect(set.put("/demo/parts.bin?partNumber=1&uploadId="+id, "123456"), http.StatusOK)
	set.expect(set.put("/demo/parts.bin?partNumber=2&uploadId="+id, "123456"), http.StatusBadRequest, "EntityTooLarge")
	set.expect(set.put("/demo/copy.txt", "", "X-Amz-Copy-Source", "demo/sub/b.txt"), http.StatusOK)
	set.write("large.txt", "eleven chars")
	set.expect(set.put("/demo/copy2.txt", "", "X-Amz-Copy-Source", "demo/large.txt"), http.StatusBadRequest, "EntityTooLarge")
	set.expect(set.put("/demo/parts.bin?partNumber=2&uploadId="+id, "", "X-Amz-Copy-Source", "demo/large.txt"), http.StatusBadRequest, "EntityTooLarge")
	testkit.NewCheck(t).True(!set.exists("big.txt") && !set.exists("copy2.txt"))
}

func TestAnAppWithLittleRoomCannotPassItsSpace(t *testing.T) {
	set := newRig(t)
	set.limits("null", "40")
	set.expect(set.put("/demo/a.txt", "1234567890"), http.StatusOK)
	set.expect(set.put("/demo/b.txt", strings.Repeat("x", 40)), http.StatusForbidden, "QuotaExceeded", "This app has no room left")
	set.expect(set.put("/demo/c.txt", "12"), http.StatusOK)
	testkit.NewCheck(t).True(!set.exists("b.txt"))
	id := set.started("/demo/p.bin")
	set.expect(set.put("/demo/p.bin?partNumber=1&uploadId="+id, strings.Repeat("y", 40)), http.StatusForbidden, "QuotaExceeded")
}

func TestAnUploadThatFailsGivesItsRoomBack(t *testing.T) {
	set := newRig(t)
	set.limits("null", "40")
	set.expect(set.put("/demo/a.txt", "12345", "Content-MD5", "1B2M2Y8AsgTpgAmY7PhCfg=="), http.StatusBadRequest, "BadDigest")
	set.expect(set.put("/demo/b.txt", "123456789012345678"), http.StatusOK)
}

func TestALimitedAppMustSayHowLongItsBodyIs(t *testing.T) {
	set := newRig(t)
	set.limits("100", "100")
	request := set.asked(http.MethodPut, "/demo/a.txt", "x")
	request.Header.Del("Content-Length")
	set.expect(set.read(set.gateway.Put(request, set.bodyFile("x"))), http.StatusLengthRequired, "MissingContentLength")
	id := set.started("/demo/b.bin")
	part := set.asked(http.MethodPut, "/demo/b.bin?partNumber=1&uploadId="+id, "x")
	part.Header.Del("Content-Length")
	set.expect(set.read(set.gateway.Put(part, set.bodyFile("x"))), http.StatusLengthRequired, "MissingContentLength")
}

func (set rig) state(parts ...string) string {
	return filepath.Join(append([]string{set.config, "rooms", "demo"}, parts...)...)
}

func TestTheUsedSpaceIsCountedAgainWhenItIsOld(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.MkdirAll(set.state(), 0o700))
	testkit.NewCheck(t).NoError(os.WriteFile(set.state("used.json"), []byte(`{"used":1000,"counted":1}`), 0o600))
	set.limits("null", "100")
	set.expect(set.put("/demo/a.txt", "1"), http.StatusOK)
}

func TestACountThatSaysFullIsDoneAgain(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.MkdirAll(set.state(), 0o700))
	counted := strconv.FormatInt(time.Now().Unix(), 10)
	testkit.NewCheck(t).NoError(os.WriteFile(set.state("used.json"), []byte(`{"used":1000,"counted":`+counted+`}`), 0o600))
	set.limits("null", "100")
	set.expect(set.put("/demo/a.txt", "1"), http.StatusOK)
}

func TestSpaceHeldByAnUploadThatStillRunsCounts(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.MkdirAll(set.state(), 0o700))
	live, err := os.Create(set.state("hold-live"))
	testkit.NewCheck(t).NoError(err)
	defer live.Close()
	_, err = live.WriteString("90")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).NoError(syscall.Flock(int(live.Fd()), syscall.LOCK_EX))
	testkit.NewCheck(t).NoError(os.WriteFile(set.state("hold-dead"), []byte("90"), 0o600))
	set.limits("null", "100")
	set.expect(set.put("/demo/a.txt", "12345678901234567890"), http.StatusForbidden, "QuotaExceeded")
	_, err = os.Stat(set.state("hold-dead"))
	testkit.NewCheck(t).True(os.IsNotExist(err))
}

func TestSpaceThatCannotBeHeldStopsTheUpload(t *testing.T) {
	set := newRig(t)
	testkit.NewCheck(t).NoError(os.WriteFile(filepath.Join(set.config, "rooms"), nil, 0o600))
	set.limits("null", "100")
	set.expect(set.put("/demo/a.txt", "1"), http.StatusInternalServerError, "InternalError")
	testkit.NewCheck(t).True(!set.exists("a.txt"))
}

func TestAHoldWithoutRoomLimitsIsNothing(t *testing.T) {
	room := s3.NewRoom(s3.Place{Bucket: "demo", Folder: t.TempDir(), Settings: t.TempDir()})
	hold, err := room.Hold(10)
	testkit.NewCheck(t).NoError(err)
	hold.Release(true)
	hold.Release(false)
}
