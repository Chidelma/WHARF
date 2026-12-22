package search_test

import (
	"errors"
	"io"
	"net/url"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
	"time"

	"wharf/browse"
	"wharf/search"
	"wharf/testkit"
)

func tree(t *testing.T) string {
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Photos", "Beach Trip"), 0o755)
	os.MkdirAll(filepath.Join(root, "Backup.sparsebundle", "bands"), 0o755)
	os.MkdirAll(filepath.Join(root, ".wharf-trash"), 0o755)
	os.MkdirAll(filepath.Join(root, "Vaults"), 0o755)
	for path, text := range map[string]string{
		"Photos/beach.JPG": "aaaa", "Photos/Beach Trip/sunset beach.png": strings.Repeat("a", 2000),
		"Photos/Beach Trip/notes.txt": "beach day", "beach plan.md": "plan", ".beach-secret": "hidden",
		".wharf-trash/old beach.jpg": "x", "Backup.sparsebundle/bands/beachband": "1", "Vaults/beach.txt": "1",
	} {
		os.WriteFile(filepath.Join(root, path), []byte(text), 0o644)
	}
	os.Symlink(filepath.Join(root, "beach plan.md"), filepath.Join(root, "beach link"))
	return root
}

func startAt(root string) search.Start {
	return search.Start{
		Folders: []search.StartFolder{{Real: root}},
		Private: browse.NewPrivateFolders([]string{filepath.Join(root, "Vaults")}),
	}
}

func hits(query search.Query, start search.Start, limits search.Limits) (string, search.Hit) {
	names, last := []string{}, search.Hit{}
	walk := search.NewWalk(query, start, limits, func(hit search.Hit) error {
		last = hit
		if hit.Item != nil {
			names = append(names, hit.Folder+"|"+hit.Item.Name)
		}
		return nil
	})
	_ = walk.Run()
	return strings.Join(names, ","), last
}

func found(t *testing.T, query search.Query) string {
	names, last := hits(query, startAt(tree(t)), search.UsualLimits())
	testkit.NewCheck(t).True(last.Done && !last.Truncated)
	return names
}

func TestEveryFolderIsSearched(t *testing.T) {
	testkit.NewCheck(t).Equal("|beach plan.md,|.beach-secret,Photos|beach.JPG,Photos|Beach Trip,Photos/Beach Trip|sunset beach.png", found(t, search.Query{Text: "beach"}))
}

func TestEveryWordMustMatch(t *testing.T) {
	testkit.NewCheck(t).Equal("Photos/Beach Trip|sunset beach.png", found(t, search.Query{Text: "BEACH sun"}))
}

func TestOnlyFoldersOrOnlyFiles(t *testing.T) {
	testkit.NewCheck(t).Equal("Photos|Beach Trip", found(t, search.Query{Text: "beach", Kind: "folder"}))
	testkit.NewCheck(t).True(!strings.Contains(found(t, search.Query{Text: "beach", Kind: "file"}), "Photos|Beach Trip"))
	testkit.NewCheck(t).True(strings.Contains(found(t, search.Query{Text: "beach", Kind: "other"}), "Beach Trip"))
}

func TestExtensionsFilterFiles(t *testing.T) {
	testkit.NewCheck(t).Equal("Photos|beach.JPG,Photos/Beach Trip|sunset beach.png", found(t, search.Query{Text: "beach", Extensions: " jpg, ,png"}))
	testkit.NewCheck(t).Equal("", found(t, search.Query{Text: "secret", Extensions: "secret"}))
}

func TestSizesAndDatesFilter(t *testing.T) {
	testkit.NewCheck(t).Equal("Photos/Beach Trip|sunset beach.png", found(t, search.Query{Text: "beach", Smallest: 1000}))
	testkit.NewCheck(t).Equal("|beach plan.md,Photos|beach.JPG", found(t, search.Query{Text: "beach", Largest: 5, Kind: "file", Extensions: "jpg,md"}))
	testkit.NewCheck(t).Equal("", found(t, search.Query{Text: "beach", After: uint64(time.Now().Unix()) + 3600}))
}

func TestAnEmptyQueryFindsNothing(t *testing.T) {
	testkit.NewCheck(t).Equal("", found(t, search.Query{Text: "  "}))
	testkit.NewCheck(t).True(search.NewFilter(search.Query{}).Empty())
}

func TestSharedFilesAreSearchedFirst(t *testing.T) {
	seen := int64(5)
	start := search.Start{Files: []browse.ItemView{{Name: "beach a", Kind: "file", ModifiedSeconds: &seen}}, Private: browse.NewPrivateFolders(nil)}
	names, _ := hits(search.Query{Text: "beach", After: 4}, start, search.UsualLimits())
	testkit.NewCheck(t).Equal("|beach a", names)
}

func TestASearchStopsAtItsLimits(t *testing.T) {
	for _, limits := range []search.Limits{{Hits: 1, Scanned: 100, Time: time.Minute, Report: time.Hour}, {Hits: 100, Scanned: 2, Time: time.Minute, Report: time.Hour}, {Hits: 100, Scanned: 100, Report: time.Hour}} {
		_, last := hits(search.Query{Text: "beach"}, startAt(tree(t)), limits)
		testkit.NewCheck(t).True(last.Done && last.Truncated)
	}
}

func TestProgressIsReported(t *testing.T) {
	reports := 0
	walk := search.NewWalk(search.Query{Text: "zzz"}, startAt(tree(t)), search.Limits{Hits: 1, Scanned: 100, Time: time.Minute}, func(hit search.Hit) error {
		reports++
		return nil
	})
	testkit.NewCheck(t).NoError(walk.Run())
	testkit.NewCheck(t).True(reports > 2)
}

func TestASearchStopsWhenNobodyListens(t *testing.T) {
	gone := errors.New("gone")
	for _, query := range []search.Query{{Text: "beach"}, {Text: "zzz"}} {
		walk := search.NewWalk(query, startAt(tree(t)), search.Limits{Hits: 100, Scanned: 100, Time: time.Minute}, func(search.Hit) error { return gone })
		testkit.NewCheck(t).True(walk.Run() == gone)
	}
}

func TestAQueryIsRead(t *testing.T) {
	read, err := search.QueryReader{}.From(url.Values{"path": {"a"}, "query": {"q"}, "kind": {"file"}, "extensions": {"x"}, "after": {"1"}, "min_bytes": {"2"}, "max_bytes": {"3"}})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(read == search.Query{Path: "a", Text: "q", Kind: "file", Extensions: "x", After: 1, Smallest: 2, Largest: 3})
}

func TestABadNumberIsRefused(t *testing.T) {
	for _, name := range []string{"after", "min_bytes", "max_bytes"} {
		_, err := search.QueryReader{}.From(url.Values{name: {"-1"}})
		testkit.NewCheck(t).True(err != nil)
	}
}

func TestTheAnswerStreamsEvents(t *testing.T) {
	answer := search.Stream{}.Answer(search.Query{Text: "plan"}, startAt(tree(t)))
	body, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("text/event-stream", answer.Header.Get("Content-Type"))
	testkit.NewCheck(t).True(strings.HasPrefix(string(body), "event: found\ndata: {\"query\":\"plan\",\"folder\":\"\",\"item\":{\"name\":\"beach plan.md\""))
	testkit.NewCheck(t).True(strings.HasSuffix(string(body), "\"done\":true,\"truncated\":false}\n\nevent: end\ndata: {}\n\n"))
}

func TestAClosedAnswerStopsTheSearch(t *testing.T) {
	answer := search.Stream{}.Answer(search.Query{Text: "plan"}, startAt(tree(t)))
	testkit.NewCheck(t).NoError(answer.Body.Close())
	_, err := answer.Body.Read(make([]byte, 1))
	testkit.NewCheck(t).True(err != nil)
}

func places(root string) []search.RecentPlace {
	start := search.Start{Folders: []search.StartFolder{{Real: root}}}
	return []search.RecentPlace{{Drive: "mine-k", Title: "My files", Start: start}}
}

func TestRecentShowsTheNewestShownFiles(t *testing.T) {
	root := tree(t)
	old := time.Unix(1000, 0)
	os.Chtimes(filepath.Join(root, "beach plan.md"), old, old)
	files := search.NewRecentWalk().Newest(places(root))
	names := []string{}
	for _, file := range files {
		names = append(names, file.Folder+"|"+file.Item.Name)
	}
	testkit.NewCheck(t).True(len(names) == 5)
	testkit.NewCheck(t).Equal("|beach plan.md", names[4])
	testkit.NewCheck(t).True(!strings.Contains(strings.Join(names, ","), "secret"))
}

func TestRecentKeepsOnlyTheNewestFifty(t *testing.T) {
	root := t.TempDir()
	for number := range 2100 {
		os.WriteFile(filepath.Join(root, strconv.Itoa(number)), nil, 0o644)
	}
	testkit.NewCheck(t).True(len(search.NewRecentWalk().Newest(places(root))) == 50)
}

func TestRecentKeepsSharedFilesWithNoDate(t *testing.T) {
	start := search.Start{Files: []browse.ItemView{{Name: "a"}, {Name: "b"}}}
	files := search.NewRecentWalk().Newest([]search.RecentPlace{{Start: start}})
	testkit.NewCheck(t).True(len(files) == 2)
}
