package settings_test

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"testing"

	"wharf/network"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
)

func settingsWith(t *testing.T, text string) string {
	file := filepath.Join(t.TempDir(), "server.json")
	os.WriteFile(file, []byte(text), 0o600)
	return file
}

func documentOf(t *testing.T, file string) map[string]any {
	document := map[string]any{}
	data, _ := os.ReadFile(file)
	testkit.NewCheck(t).NoError(json.Unmarshal(data, &document))
	return document
}

func textOf(value any) string {
	data, _ := json.Marshal(value)
	return string(data)
}

func TestSharingADriveAddsOrReplacesIt(t *testing.T) {
	file := settingsWith(t, `{"listen":"127.0.0.1:1","shared_drives":[{"path":"/a","access":"read-only"}]}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).Share(settings.SharedDrive{Path: "/b", Access: "read-only"}))
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).Share(settings.SharedDrive{Path: "/a", Access: "read-write"}))
	document := documentOf(t, file)
	testkit.NewCheck(t).Equal(`[{"access":"read-write","path":"/a"},{"access":"read-only","path":"/b"}]`, textOf(document["shared_drives"]))
	testkit.NewCheck(t).Equal(`"127.0.0.1:1"`, textOf(document["listen"]))
	stat, _ := os.Stat(file)
	testkit.NewCheck(t).True(stat.Mode().Perm() == 0o600)
}

func TestSharingAFirstDriveMakesTheList(t *testing.T) {
	file := settingsWith(t, `{}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).Share(settings.SharedDrive{Path: "/a", Access: "read-only"}))
	testkit.NewCheck(t).Equal(`[{"access":"read-only","path":"/a"}]`, textOf(documentOf(t, file)["shared_drives"]))
}

func TestStoppingADriveClosesItForPeople(t *testing.T) {
	file := settingsWith(t, `{"shared_drives":[{"path":"/a","access":"read-only"},{"path":"/b","access":"read-only"}],"people":{"drives":["/a","/b"],"limits":{"x":1}}}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).StopSharing("/a"))
	document := documentOf(t, file)
	testkit.NewCheck(t).Equal(`[{"access":"read-only","path":"/b"}]`, textOf(document["shared_drives"]))
	testkit.NewCheck(t).Equal(`{"drives":["/b"],"limits":{"x":1}}`, textOf(document["people"]))
}

func TestStoppingTheLastDriveLeavesNoEmptyPeople(t *testing.T) {
	file := settingsWith(t, `{"shared_drives":[{"path":"/a","access":"read-only"}],"people":{"drives":["/a"]}}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).StopSharing("/a"))
	testkit.NewCheck(t).Equal(`{"shared_drives":[]}`, textOf(documentOf(t, file)))
}

func stopIsRefused(t *testing.T, text string) bool {
	var bad *problem.BadRequest
	return errors.As(settings.NewSettingsFile(settingsWith(t, text)).StopSharing("/a"), &bad)
}

func shareIsRefused(t *testing.T, text string) bool {
	var bad *problem.BadRequest
	return errors.As(settings.NewSettingsFile(settingsWith(t, text)).Share(settings.SharedDrive{Path: "/a"}), &bad)
}

func TestBrokenJsonIsNotSaved(t *testing.T) {
	testkit.NewCheck(t).True(stopIsRefused(t, `{`))
	testkit.NewCheck(t).True(shareIsRefused(t, `{`))
}

func TestABrokenDriveListIsNotSaved(t *testing.T) {
	testkit.NewCheck(t).True(stopIsRefused(t, `{"shared_drives":"x"}`))
	testkit.NewCheck(t).True(shareIsRefused(t, `{"shared_drives":"x"}`))
}

func TestBrokenPeopleSettingsAreNotSaved(t *testing.T) {
	testkit.NewCheck(t).True(stopIsRefused(t, `{"people":"x"}`))
	testkit.NewCheck(t).True(stopIsRefused(t, `{"people":{"drives":"x"}}`))
}

func TestAMissingOrLockedSettingsFileIsNotSaved(t *testing.T) {
	var bad *problem.BadRequest
	err := settings.NewSettingsFile(filepath.Join(t.TempDir(), "none.json")).StopSharing("/a")
	testkit.NewCheck(t).True(errors.As(err, &bad))
	file := settingsWith(t, `{}`)
	os.Chmod(filepath.Dir(file), 0o500)
	defer os.Chmod(filepath.Dir(file), 0o700)
	err = settings.NewSettingsFile(file).StopSharing("/a")
	testkit.NewCheck(t).True(errors.As(err, &bad))
}

func TestLoadingRemembersTheSettingsFile(t *testing.T) {
	file := settingsWith(t, `{}`)
	found, err := settings.Load(file)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal(file, found.File)
}

func TestStoppingTheLastDriveDropsDefaultLimits(t *testing.T) {
	file := settingsWith(t, `{"shared_drives":[],"people":{"drives":["/a"],"limits":{"file_bytes":null}}}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).StopSharing("/a"))
	testkit.NewCheck(t).Equal(`{"shared_drives":[]}`, textOf(documentOf(t, file)))
}

func TestStoppingTheLastDriveKeepsSetLimits(t *testing.T) {
	file := settingsWith(t, `{"shared_drives":[],"people":{"drives":["/a"],"limits":{"file_bytes":5}}}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).StopSharing("/a"))
	testkit.NewCheck(t).Equal(`{"limits":{"file_bytes":5}}`, textOf(documentOf(t, file)["people"]))
}

func TestSavingBucketsKeepsOtherSettings(t *testing.T) {
	file := settingsWith(t, `{"listen":"127.0.0.1:1"}`)
	bucket := settings.ConnectedBucket{Id: "abc", Name: "Photos", Endpoint: "https://s3.example.com", Region: "us-east-1", Bucket: "photos", Profile: "default", PathStyle: true}
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).SaveBuckets([]settings.ConnectedBucket{bucket}))
	document := documentOf(t, file)
	testkit.NewCheck(t).Equal(`[{"bucket":"photos","endpoint":"https://s3.example.com","id":"abc","name":"Photos","path_style":true,"profile":"default","region":"us-east-1"}]`, textOf(document["connected_buckets"]))
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).SaveBuckets(nil))
	testkit.NewCheck(t).Equal(`{"listen":"127.0.0.1:1"}`, textOf(documentOf(t, file)))
}

func TestOpeningADriveForPeopleSharesItForWriting(t *testing.T) {
	file := settingsWith(t, `{"people":{"drives":["/b","/a"]}}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).OpenForPeople("/b"))
	document := documentOf(t, file)
	testkit.NewCheck(t).Equal(`[{"access":"read-write","path":"/b"}]`, textOf(document["shared_drives"]))
	testkit.NewCheck(t).Equal(`{"drives":["/a","/b"]}`, textOf(document["people"]))
}

func TestClosingADriveForPeopleKeepsItShared(t *testing.T) {
	file := settingsWith(t, `{"shared_drives":[{"path":"/a","access":"read-write"}],"people":{"drives":["/a","/b"]}}`)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).CloseForPeople(func(path string) bool { return path == "/a" }))
	document := documentOf(t, file)
	testkit.NewCheck(t).Equal(`[{"access":"read-write","path":"/a"}]`, textOf(document["shared_drives"]))
	testkit.NewCheck(t).Equal(`{"drives":["/b"]}`, textOf(document["people"]))
}

func TestTheLargestFileIsSetAndCleared(t *testing.T) {
	file := settingsWith(t, `{"people":{"drives":["/a"]}}`)
	size := uint64(9)
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).SetLimits(settings.PeopleLimits{FileBytes: &size}))
	testkit.NewCheck(t).Equal(`{"drives":["/a"],"limits":{"file_bytes":9}}`, textOf(documentOf(t, file)["people"]))
	testkit.NewCheck(t).NoError(settings.NewSettingsFile(file).SetLimits(settings.PeopleLimits{}))
	testkit.NewCheck(t).Equal(`{"drives":["/a"],"limits":{}}`, textOf(documentOf(t, file)["people"]))
}

func TestTheNetworkSourceIsSavedAndRemoved(t *testing.T) {
	path := filepath.Join(t.TempDir(), "server.json")
	check := testkit.NewCheck(t)
	check.NoError(os.WriteFile(path, []byte(`{"s3_listen":"a"}`), 0o600))
	file := settings.NewSettingsFile(path)
	addresses, err := network.ParseAddressList([]string{"127.0.0.1"})
	check.NoError(err)
	check.NoError(file.SavePeopleFrom(settings.PeopleSource{Header: "X-User", Proxies: addresses}))
	found, err := settings.Load(path)
	check.NoError(err)
	check.Equal("X-User", found.PeopleFrom.Header)
	check.NoError(file.RemovePeopleFrom())
	found, err = settings.Load(path)
	check.NoError(err)
	check.True(found.PeopleFrom == nil && found.S3Listen == "a")
}
