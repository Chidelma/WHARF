package remote_test

import (
	"context"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/remote"
	"wharf/testkit"
)

func filesAt(bucket *testkit.FakeBucket) remote.FileStore {
	return storeAt(bucket.Address, "photos", "us-east-1").Files(context.Background()).WithSizes(10, 4)
}

func fileWith(t *testing.T, text string) string {
	path := filepath.Join(t.TempDir(), "file")
	os.WriteFile(path, []byte(text), 0o600)
	return path
}

func TestAllPagesOfABucketAreListed(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Put("a", "1")
	bucket.Put("b/c", "22")
	bucket.Put("d", "333")
	bucket.Put("untagged", "4444")
	found, err := filesAt(bucket).List()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(len(found) == 4 && found["b/c"].Size == 2 && found["untagged"].Tag != "" && bucket.Count("LIST") == 2)
}

func TestAnUntaggedObjectThatIsGoneIsLeftOut(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Put("untagged", "1")
	bucket.Before = func(action string) {
		map[string]func(){"HEAD": func() { bucket.Remove("untagged") }, "LIST": func() {}}[action]()
	}
	found, err := filesAt(bucket).List()
	testkit.NewCheck(t).True(err == nil && len(found) == 0)
}

func TestASmallFileIsSentWhole(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	object, err := filesAt(bucket).Upload("a b/ü.txt", fileWith(t, "hello"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("hello", bucket.Text("a b/ü.txt"))
	head, present, err := filesAt(bucket).Head("a b/ü.txt")
	testkit.NewCheck(t).True(present && err == nil && head == object)
}

func TestAnEmptyFileIsSent(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	object, err := filesAt(bucket).Upload("empty", fileWith(t, ""))
	testkit.NewCheck(t).True(err == nil && object.Size == 0 && bucket.Keys() == "empty")
}

func TestALargeFileIsSentInParts(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	object, err := filesAt(bucket).Upload("big", fileWith(t, "0123456789ab!"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal(`"many-4"`, object.Tag)
	testkit.NewCheck(t).True(bucket.Text("big") == "0123456789ab!" && object.Size == 13)
}

func TestABrokenUploadInPartsIsStopped(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Refuse["PART"] = 403
	_, part := filesAt(bucket).Upload("big", fileWith(t, "0123456789ab"))
	delete(bucket.Refuse, "PART")
	bucket.Refuse["FINISH"] = 200
	_, finish := filesAt(bucket).Upload("big", fileWith(t, "0123456789ab"))
	bucket.Refuse["START"] = 403
	_, start := filesAt(bucket).Upload("big", fileWith(t, "0123456789ab"))
	testkit.NewCheck(t).True(part != nil && finish != nil && start != nil && bucket.Count("ABORT") == 2 && bucket.Keys() == "")
}

func TestAnUnreadableAnswerIsAnError(t *testing.T) {
	server := testkit.NewFakeBucket(t)
	server.Refuse["START"] = 204
	_, err := filesAt(server).Upload("big", fileWith(t, "0123456789ab"))
	testkit.NewCheck(t).True(err != nil)
}

func TestObjectsAreCopiedAndDeleted(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Put("a b(1)/ü", "x")
	testkit.NewCheck(t).NoError(filesAt(bucket).Copy("a b(1)/ü", "kept/ü"))
	testkit.NewCheck(t).NoError(filesAt(bucket).Delete("a b(1)/ü"))
	testkit.NewCheck(t).Equal("kept/ü", bucket.Keys())
	testkit.NewCheck(t).Equal("x", bucket.Text("kept/ü"))
	bucket.Refuse["COPY"] = 200
	testkit.NewCheck(t).True(filesAt(bucket).Copy("kept/ü", "b") != nil)
}

func TestABusyServiceIsAskedAgain(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	bucket.Refuse["DELETE"] = 503
	err := filesAt(bucket).WithPause(testkit.NoPause).Delete("a")
	testkit.NewCheck(t).True(err != nil && bucket.Count("DELETE") == 3)
}

func TestAFileThatCannotBeReadIsAnError(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	_, missing := filesAt(bucket).Upload("a", filepath.Join(t.TempDir(), "none"))
	_, folder := filesAt(bucket).Upload("a", t.TempDir())
	locked := fileWith(t, "x")
	os.Chmod(locked, 0)
	_, unreadable := filesAt(bucket).Upload("a", locked)
	testkit.NewCheck(t).True(missing != nil && folder != nil && unreadable != nil && bucket.Keys() == "")
}

func TestAFarServiceIsAnError(t *testing.T) {
	files := storeAt("http://127.0.0.1:9", "photos", "us-east-1").Files(context.Background()).WithPause(testkit.NoPause)
	_, _, head := files.Head("a")
	_, list := files.List()
	wrong := storeAt("http://bad host", "photos", "us-east-1").Files(context.Background()).WithPause(testkit.NoPause)
	testkit.NewCheck(t).True(head != nil && list != nil && files.Delete("a") != nil && wrong.Delete("a") != nil)
}

func TestACutAnswerIsAnError(t *testing.T) {
	store, _ := textsAt(t, "photos")
	files := store.Files(context.Background()).WithPause(testkit.NoPause)
	testkit.NewCheck(t).True(files.Delete("short") != nil)
}

func TestAStoppedListIsAnError(t *testing.T) {
	bucket := testkit.NewFakeBucket(t)
	stopped, stop := context.WithCancel(context.Background())
	stop()
	_, err := storeAt(bucket.Address, "photos", "us-east-1").Files(stopped).List()
	testkit.NewCheck(t).True(err != nil && strings.Contains(err.Error(), "canceled"))
}

func TestAMissingObjectHasNoSize(t *testing.T) {
	object, present, err := filesAt(testkit.NewFakeBucket(t)).Head("none")
	testkit.NewCheck(t).True(!present && err == nil && object == remote.StoredObject{})
}
