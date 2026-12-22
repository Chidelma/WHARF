package places_test

import (
	"errors"
	"os"
	"path/filepath"
	"testing"
	"time"

	"wharf/live"
	"wharf/places"
	"wharf/testkit"
)

func opened(found places.Places) func() (places.Places, error) {
	return func() (places.Places, error) { return found, nil }
}

func newsAfter(feed *live.Feed) string {
	target := make([]byte, 200)
	count, _ := feed.Read(target)
	return string(target[:count])
}

func noPause(time.Duration) {}

func changedEvent(path string) string {
	return "event: changed\ndata: {\"path\":\"" + path + "\"}\n\n"
}

func TestANewFileInAWatchedFolderIsNews(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	mine, err := places.NewFolderNews(opened(found), "Docs").Feed(person("ada"), "mine-"+key, noPause)
	testkit.NewCheck(t).NoError(err)
	shared, err := places.NewFolderNews(opened(found), "Docs").Feed(person("Bea"), "shared-"+key, noPause)
	testkit.NewCheck(t).NoError(err)
	os.WriteFile(filepath.Join(root, "Vaults", "ada", "Docs", "new.txt"), []byte("n"), 0o644)
	testkit.NewCheck(t).Equal(changedEvent("Docs"), newsAfter(mine))
	testkit.NewCheck(t).Equal(changedEvent("Docs"), newsAfter(shared))
	testkit.NewCheck(t).Equal("event: heartbeat\ndata: \n\n", newsAfter(mine))
}

func TestAnUploadInProgressIsNotNews(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	feed, err := places.NewFolderNews(opened(found), "").Feed(admin(), key, noPause)
	testkit.NewCheck(t).NoError(err)
	os.WriteFile(filepath.Join(root, ".0123456789abcdef0123456789abcdef.wharf-upload"), []byte("n"), 0o644)
	testkit.NewCheck(t).Equal("event: heartbeat\ndata: \n\n", newsAfter(feed))
}

func TestANewShareIsNewsInTheSharedList(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	feed, err := places.NewFolderNews(opened(found), "").Feed(person("Bea"), "shared-"+key, noPause)
	testkit.NewCheck(t).NoError(err)
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte(`{"shares":[]}`), 0o600)
	testkit.NewCheck(t).Equal(changedEvent(""), newsAfter(feed))
}

func TestALostFolderAndLostSettingsAreNews(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	broken := false
	open := func() (places.Places, error) {
		return found, map[bool]error{true: errors.New("broken")}[broken]
	}
	feed, err := places.NewFolderNews(open, "Docs").Feed(person("ada"), "mine-"+key, noPause)
	testkit.NewCheck(t).NoError(err)
	os.RemoveAll(filepath.Join(root, "Vaults", "ada", "Docs"))
	testkit.NewCheck(t).Equal(changedEvent("Docs"), newsAfter(feed))
	broken = true
	testkit.NewCheck(t).Equal(changedEvent("Docs"), newsAfter(feed))
}

func TestAnArchiveAndABucketStayQuiet(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	addZip(filepath.Join(root, "pack.zip"))
	archive, err := places.NewFolderNews(opened(found), "pack.zip").Feed(admin(), key, noPause)
	testkit.NewCheck(t).NoError(err)
	bucket, err := places.NewFolderNews(opened(found), "").Feed(admin(), "bucket-x", noPause)
	testkit.NewCheck(t).NoError(err)
	addZip(filepath.Join(root, "pack 2.zip"))
	testkit.NewCheck(t).Equal("event: heartbeat\ndata: \n\n", newsAfter(archive))
	testkit.NewCheck(t).Equal("event: heartbeat\ndata: \n\n", newsAfter(bucket))
}

func TestOnlyAnOpenFolderIsWatched(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	cases := map[string]error{}
	_, cases["admin"] = places.NewFolderNews(opened(found), "").Feed(person("ada"), key, noPause)
	_, cases["vaults"] = places.NewFolderNews(opened(found), "Vaults").Feed(admin(), key, noPause)
	_, cases["path"] = places.NewFolderNews(opened(found), "Trip/..").Feed(admin(), key, noPause)
	_, cases["settings"] = places.NewFolderNews(func() (places.Places, error) { return found, errors.New("broken") }, "").Feed(admin(), key, noPause)
	want := map[string]string{
		"admin":    "only an admin can do this",
		"vaults":   "this folder does not exist",
		"path":     "this path is not allowed",
		"settings": "broken",
	}
	for name, err := range cases {
		testkit.NewCheck(t).Equal(want[name], err.Error())
	}
}
