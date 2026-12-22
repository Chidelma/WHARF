package places_test

import (
	"encoding/json"
	"io"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"wharf/places"
	"wharf/search"
	"wharf/testkit"
)

func searched(t *testing.T, answer *http.Response, err error) string {
	testkit.NewCheck(t).NoError(err)
	body, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).NoError(err)
	names := []string{}
	for _, line := range strings.Split(string(body), "\n") {
		hit := search.Hit{}
		if json.Unmarshal([]byte(strings.TrimPrefix(line, "data: ")), &hit) == nil && hit.Item != nil {
			names = append(names, hit.Folder+"|"+hit.Item.Name)
		}
	}
	slices.Sort(names)
	return strings.Join(names, ",")
}

func look(found places.Places, visitor places.Visitor, id string, values url.Values) (*http.Response, error) {
	return found.Searching().Search(visitor, id, values)
}

func words(text string) url.Values {
	return url.Values{"query": {text}}
}

func refusedSearch(t *testing.T, visitor places.Visitor, id string, values url.Values) string {
	found, key, _ := filesSetUp(t)
	_, err := look(found, visitor, id+key, values)
	return err.Error()
}

func recentNames(t *testing.T, visitor places.Visitor) string {
	found, key, _ := filesSetUp(t)
	files, err := found.Searching().Recent(visitor, key)
	testkit.NewCheck(t).NoError(err)
	names := []string{}
	for _, file := range files {
		names = append(names, file.Place+":"+file.Folder+":"+file.Item.Name)
	}
	slices.Sort(names)
	return strings.Join(names, ",")
}

func TestTheAdminSearchesADriveButNotTheVaults(t *testing.T) {
	found, key, _ := filesSetUp(t)
	answer, err := look(found, admin(), key, words("txt"))
	testkit.NewCheck(t).Equal("|Photos.txt", searched(t, answer, err))
}

func TestAPersonSearchesTheirFiles(t *testing.T) {
	found, key, _ := filesSetUp(t)
	answer, err := look(found, person("ada"), "mine-"+key, words("txt"))
	testkit.NewCheck(t).Equal("|note.txt,|secret.txt", searched(t, answer, err))
}

func TestAPersonSearchesOneOfTheirFolders(t *testing.T) {
	found, key, _ := filesSetUp(t)
	answer, err := look(found, person("ada"), "mine-"+key, url.Values{"path": {"Docs"}, "query": {"trip"}})
	testkit.NewCheck(t).Equal("Docs|Trip", searched(t, answer, err))
}

func TestAPersonSearchesWhatWasSharedWithThem(t *testing.T) {
	found, key, _ := filesSetUp(t)
	answer, err := look(found, person("Bea"), "shared-"+key, words("note"))
	testkit.NewCheck(t).Equal("|Note", searched(t, answer, err))
}

func TestASharedFolderIsWalked(t *testing.T) {
	found, key := sharedSetUp(t, "read-write")
	_, err := found.Searching().Recent(person("Bea"), key)
	testkit.NewCheck(t).NoError(err)
	answer, err := look(found, person("Bea"), "shared-"+key, words("trip"))
	testkit.NewCheck(t).True(!strings.Contains(searched(t, answer, err), "note"))
}

func TestSearchIsRefusedWhenItIsWrong(t *testing.T) {
	check := testkit.NewCheck(t)
	check.Equal("a search number must be 0 or more", refusedSearch(t, admin(), "", url.Values{"after": {"-1"}}))
	check.Equal("this drive is not shared", refusedSearch(t, admin(), "0", words("a")))
	check.Equal("this folder does not exist", refusedSearch(t, admin(), "", url.Values{"path": {"Nowhere"}}))
	check.True(refusedSearch(t, admin(), "", url.Values{"path": {"Photos.txt"}}) != "")
	check.Equal("this path is not allowed", refusedSearch(t, admin(), "", url.Values{"path": {".."}}))
	check.True(refusedSearch(t, person("Bea"), "", words("a")) != "")
	check.True(refusedSearch(t, person("Bea"), "shared-0", words("a")) != "")
}

func TestALinkThatLeavesTheShareIsRefused(t *testing.T) {
	found, key, root := filesSetUp(t)
	os.Symlink(root, filepath.Join(root, "Vaults", "ada", "out"))
	_, err := look(found, person("ada"), "mine-"+key, url.Values{"path": {"out"}})
	testkit.NewCheck(t).True(err != nil)
}

func TestAPersonsRecentFiles(t *testing.T) {
	testkit.NewCheck(t).Equal("My files::note.txt,My files::secret.txt", recentNames(t, person("ada")))
	testkit.NewCheck(t).Equal("Shared::Note", recentNames(t, person("Bea")))
}

func TestRecentNeedsAPersonAndADrive(t *testing.T) {
	found, key, _ := filesSetUp(t)
	_, err := found.Searching().Recent(admin(), key)
	testkit.NewCheck(t).Equal("sign in first", err.Error())
	_, err = found.Searching().Recent(person("ada"), "0000000000000000")
	testkit.NewCheck(t).True(err != nil)
}

func TestRecentReportsSharesThatCannotBeRead(t *testing.T) {
	found, key := sharingSetUpAt(t, t.TempDir(), "read-write", "not json")
	_, err := found.Searching().Recent(person("ada"), key)
	testkit.NewCheck(t).True(err != nil)
}
