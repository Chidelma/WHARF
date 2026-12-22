package passes_test

import (
	"context"
	"fmt"
	"os"
	"path/filepath"
	"testing"

	"wharf/passes"
	"wharf/remote"
	"wharf/testkit"
)

func TestTheRecordKeepsTheRustShape(t *testing.T) {
	path := filepath.Join(t.TempDir(), "sync-record.jsonl")
	os.WriteFile(path, []byte("{\"format\":\"wharf-record\",\"version\":1}\n{\"path\":\"a & b.txt\",\"local_size\":1,\"local_modified_millis\":-2,\"remote_size\":3,\"etag\":\"\\\"x\\\"\"}\n"), 0o600)
	before, _ := os.ReadFile(path)
	files, err := passes.NewRecordFile(path).Load()
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(files["a & b.txt"] == passes.SyncedFile{Local: passes.LocalFile{Size: 1, ModifiedMillis: -2}, Remote: remote.StoredObject{Size: 3, Tag: `"x"`}})
	testkit.NewCheck(t).NoError(passes.NewRecordFile(path).Save(files))
	after, _ := os.ReadFile(path)
	testkit.NewCheck(t).Equal(string(before), string(after))
}

func TestARecordThatCannotBeSavedIsAnError(t *testing.T) {
	folder := t.TempDir()
	os.WriteFile(filepath.Join(folder, "file"), nil, 0o600)
	os.MkdirAll(filepath.Join(folder, "record.tmp"), 0o700)
	os.MkdirAll(filepath.Join(folder, "taken", "x"), 0o700)
	testkit.NewCheck(t).True(passes.NewRecordFile(filepath.Join(folder, "file", "record")).Save(nil) != nil)
	testkit.NewCheck(t).True(passes.NewRecordFile(filepath.Join(folder, "record")).Save(nil) != nil)
	testkit.NewCheck(t).True(passes.NewRecordFile(filepath.Join(folder, "taken")).Save(nil) != nil)
}

func TestAPassStopsWhenTheRecordCannotBeSaved(t *testing.T) {
	setup := newPass(t)
	for number := range 260 {
		setup.write(fmt.Sprintf("%03d.txt", number), "x")
	}
	os.Mkdir(setup.record+".tmp", 0o700)
	report, err := setup.pass.Run(context.Background())
	testkit.NewCheck(t).True(err != nil && report.Uploaded >= 200 && report.Uploaded < 260)
}
