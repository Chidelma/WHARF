package places_test

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/drives"
	"wharf/places"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
	"wharf/uploads"
	"wharf/volumes"
)

func newText() string {
	return "new text"
}

func uploadTo(path string, name string) uploads.UploadStart {
	sum := sha256.Sum256([]byte(newText()))
	return uploads.UploadStart{Path: path, Name: name, Size: uint64(len(newText())), Sha256: hex.EncodeToString(sum[:])}
}

func sentFile(t *testing.T, clash uploads.ClashRule) places.UploadedFile {
	file := filepath.Join(t.TempDir(), "body")
	os.WriteFile(file, []byte(newText()), 0o600)
	return places.UploadedFile{File: file, Clash: clash}
}

func fileText(parts ...string) string {
	data, _ := os.ReadFile(filepath.Join(parts...))
	return string(data)
}

func TestUploadsLandWhereTheVisitorMayWrite(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	mine, mineErr := found.Uploading().Save(person("ada"), "mine-"+key, uploadTo("Docs", "n.txt"), sentFile(t, ""))
	shared, sharedErr := found.Uploading().Save(person("Bea"), "shared-"+key, uploadTo("Docs/Trip", "n.txt"), sentFile(t, ""))
	top, topErr := found.Uploading().Save(admin(), key, uploadTo("", "n.txt"), sentFile(t, ""))
	testkit.NewCheck(t).NoError(errors.Join(mineErr, sharedErr, topErr))
	testkit.NewCheck(t).Equal("n.txt n.txt n.txt", mine[0]+" "+shared[0]+" "+top[0])
	testkit.NewCheck(t).Equal(newText(), fileText(root, "Vaults", "ada", "Docs", "n.txt"))
	testkit.NewCheck(t).Equal(newText(), fileText(root, "Vaults", "ada", "Docs", "Trip", "n.txt"))
	testkit.NewCheck(t).Equal(newText(), fileText(root, "n.txt"))
}

func TestTheCheckTellsOfAClash(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	taken, err := found.Uploading().Clashes(person("ada"), "mine-"+key, uploadTo("", "note.txt"))
	testkit.NewCheck(t).NoError(err)
	free, err := found.Uploading().Clashes(person("ada"), "mine-"+key, uploadTo("", "free.txt"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(taken && !free)
}

func editableNote(key string) string {
	return `{"shares":[` +
		`{"id":"1","label":"Docs","place":{"owner":"ada","drive":"` + key + `","path":"Docs"},"people":{"bea":"edit"}},` +
		`{"id":"2","label":"Note","place":{"owner":"ada","drive":"` + key + `","path":"note.txt"},"people":{"bea":"edit"}}]}`
}

func TestAnEditorSendsANewVersionOfASharedFile(t *testing.T) {
	found, key, root, folder := editSetUpWith(t, "read-write", editableNote)
	names, err := found.Uploading().Save(person("Bea"), "shared-"+key, uploadTo("", "Note"), sentFile(t, "replace"))
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("note.txt", strings.Join(names, ","))
	testkit.NewCheck(t).Equal(newText(), fileText(root, "Vaults", "ada", "note.txt"))
	testkit.NewCheck(t).Equal("Docs@Docs Note@note.txt", sharesIn(t, folder))
}

func TestTheSharedListTakesOnlyNewVersions(t *testing.T) {
	found, key, root, _ := editSetUpWith(t, "read-write", editableNote)
	list := "shared-" + key
	cases := map[string]error{}
	_, cases["both"] = found.Uploading().Save(person("Bea"), list, uploadTo("", "Note"), sentFile(t, "keep_both"))
	_, cases["new"] = found.Uploading().Save(person("Bea"), list, uploadTo("", "x.txt"), sentFile(t, ""))
	_, cases["folder"] = found.Uploading().Save(person("Bea"), list, uploadTo("", "Docs"), sentFile(t, "replace"))
	os.Remove(filepath.Join(root, "Vaults", "ada", "note.txt"))
	_, cases["gone"] = found.Uploading().Save(person("Bea"), list, uploadTo("", "Note"), sentFile(t, "replace"))
	open := "Open one of the shared folders first. Nothing can be added next to them"
	want := map[string]string{
		"both":   "A second copy cannot be kept next to a shared file. Choose Replace, or put the copy in My files",
		"new":    open,
		"folder": open,
		"gone":   open,
	}
	for name, err := range cases {
		testkit.NewCheck(t).Equal(want[name], err.Error())
	}
}

func TestUploadsAreRefusedWhereTheyMayNotGo(t *testing.T) {
	found, key, root, _ := editSetUp(t, "read-write")
	cases := map[string]error{}
	_, cases["view"] = found.Uploading().Save(person("Bea"), "shared-"+key, uploadTo("", "Note"), sentFile(t, "replace"))
	_, cases["admin"] = found.Uploading().Save(person("Bea"), key, uploadTo("", "x"), sentFile(t, ""))
	_, cases["inside"] = found.Uploading().Save(admin(), key, uploadTo("Vaults/ada", "x"), sentFile(t, ""))
	_, cases["vaults"] = found.Uploading().Save(admin(), key, uploadTo("", "Vaults"), sentFile(t, "replace"))
	_, cases["name"] = found.Uploading().Save(admin(), key, uploadTo("", "a/b"), sentFile(t, ""))
	_, cases["path"] = found.Uploading().Save(admin(), key, uploadTo("../x", "b"), sentFile(t, ""))
	_, cases["rule"] = found.Uploading().Save(admin(), key, uploadTo("", "b"), sentFile(t, "burn"))
	_, cases["check"] = found.Uploading().Clashes(person("Bea"), key, uploadTo("", "x"))
	want := map[string]string{
		"view":   "you can only view this. Ask the person who shared it for the right to edit",
		"admin":  "only an admin can do this",
		"inside": "this folder does not exist",
		"vaults": "this folder does not exist",
		"name":   "this name is not allowed",
		"path":   "this path is not allowed",
		"rule":   "this answer to a name clash is not allowed",
		"check":  "only an admin can do this",
	}
	for name, err := range cases {
		testkit.NewCheck(t).Equal(want[name], err.Error())
	}
	testkit.NewCheck(t).Equal("ada note", fileText(root, "Vaults", "ada", "note.txt"))
}

func TestPeopleKeepToTheFileLimitAndTheAdminDoesNot(t *testing.T) {
	root := t.TempDir()
	folder := t.TempDir()
	key := drives.DriveKey{}.Of(root)
	limit := uint64(5)
	os.WriteFile(filepath.Join(folder, "accounts.json"), []byte(`{"accounts":[{"name":"ada"}]}`), 0o600)
	people := settings.PeopleSetup{Drives: []string{root}, Limits: settings.PeopleLimits{FileBytes: &limit}}
	shared := []settings.SharedDrive{{Path: root, Access: "read-write"}}
	list := volumes.NewVolumeList(fixedMounts{paths: []string{root}}, noSpace{}, time.Second)
	found := places.New(settings.ServerSettings{SharedDrives: shared, People: people, Folder: folder}, list)
	_, err := found.Uploading().Clashes(person("ada"), "mine-"+key, uploadTo("", "x"))
	var large *problem.TooLarge
	testkit.NewCheck(t).True(errors.As(err, &large))
	testkit.NewCheck(t).Equal("this file has 8 bytes. The largest file allowed here is 5 bytes", large.Error())
	_, err = found.Uploading().Clashes(admin(), key, uploadTo("", "x"))
	testkit.NewCheck(t).NoError(err)
}

func TestSharesThatCannotBeReadStopAnUpload(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte(`{`), 0o600)
	_, err := found.Uploading().Save(person("ada"), "mine-"+key, uploadTo("", "x"), sentFile(t, ""))
	testkit.NewCheck(t).True(err != nil)
}
