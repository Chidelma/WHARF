package places_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/places"
	"wharf/problem"
	"wharf/sharing"
	"wharf/testkit"
)

func someLevel(text string) *string {
	return &text
}

func TestAPersonSeesHowAnItemIsShared(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	view, err := found.ShareSettings().Look(person("ada"), "mine-"+key, []string{"Docs"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("edit", view.People["Bea"])
	testkit.NewCheck(t).Equal("Bea,cy", strings.Join(view.Names, ","))
}

func TestAPersonSharesAnItem(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	choice := sharing.ShareChoice{People: map[string]string{"cy": "view"}}
	view, err := found.ShareSettings().SaveMany(person("ada"), "mine-"+key, []string{"Docs/a.txt"}, choice)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("view", view.People["cy"])
	testkit.NewCheck(t).Equal("Docs@Docs Note@note.txt a.txt@Docs/a.txt", sharesIn(t, folder))
}

func TestAPersonSharesManyItemsAtOnce(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	choice := sharing.ShareChoice{Everyone: someLevel("view")}
	view, err := found.ShareSettings().SaveMany(person("ada"), "mine-"+key, []string{"note.txt", "Docs", "note.txt"}, choice)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(!view.Mixed && *view.Everyone == "view")
	testkit.NewCheck(t).Equal("Docs@Docs Note@note.txt", sharesIn(t, folder))
}

func TestLookingAtDifferentItemsShowsMixed(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	view, err := found.ShareSettings().Look(person("ada"), "mine-"+key, []string{"Docs", "note.txt"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(view.Mixed)
}

func TestSharingIsRefusedWhenItIsWrong(t *testing.T) {
	found, key, _, _ := editSetUp(t, "read-write")
	settings := found.ShareSettings()
	var bad *problem.BadRequest
	var refused *problem.Forbidden
	var unopened *problem.Unopened
	var missing *problem.NotFound
	_, err := settings.SaveMany(person("ada"), "mine-"+key, []string{"Docs"}, sharing.ShareChoice{People: map[string]string{"dan": "view"}})
	testkit.NewCheck(t).True(errors.As(err, &bad))
	_, err = settings.SaveMany(person("ada"), "mine-"+key, []string{"Docs"}, sharing.ShareChoice{Everyone: someLevel("all")})
	testkit.NewCheck(t).True(errors.As(err, &unopened))
	_, err = settings.SaveMany(person("ada"), "mine-"+key, []string{"gone.txt"}, sharing.ShareChoice{Everyone: someLevel("view")})
	testkit.NewCheck(t).True(errors.As(err, &missing))
	_, err = settings.SaveMany(person("Bea"), "shared-"+key, []string{"Docs"}, sharing.ShareChoice{})
	testkit.NewCheck(t).True(errors.As(err, &refused))
	testkit.NewCheck(t).Equal("only an admin can do this", refused.Message)
	_, err = settings.Look(person("ada"), "mine-"+key, []string{"a/../b"})
	testkit.NewCheck(t).True(errors.As(err, &bad))
	_, err = settings.Look(person("ada"), "mine-"+key, nil)
	testkit.NewCheck(t).True(errors.As(err, &bad))
}

func TestBrokenSettingsFilesStopSharing(t *testing.T) {
	found, key, _, folder := editSetUp(t, "read-write")
	os.WriteFile(filepath.Join(folder, "shares.json"), []byte("{"), 0o600)
	var broken *problem.Unreadable
	_, err := found.ShareSettings().Look(person("ada"), "mine-"+key, []string{"Docs"})
	testkit.NewCheck(t).True(errors.As(err, &broken))
	_, err = found.ShareSettings().SaveMany(person("ada"), "mine-"+key, []string{"Docs"}, sharing.ShareChoice{})
	testkit.NewCheck(t).True(errors.As(err, &broken))
	os.WriteFile(filepath.Join(folder, "accounts.json"), []byte("{"), 0o600)
	_, err = found.ShareSettings().Look(person("ada"), "mine-"+key, []string{"Docs"})
	testkit.NewCheck(t).True(errors.As(err, &broken))
	_, err = found.ShareSettings().SaveMany(person("ada"), "mine-"+key, []string{"Docs"}, sharing.ShareChoice{})
	testkit.NewCheck(t).True(errors.As(err, &broken))
}

func TestSharingOpensTheSettingsFirst(t *testing.T) {
	t.Setenv("WHARF_CONFIG", "")
	_, err := places.OpenShareSettings().Look(person("ada"), "mine-0123456789abcdef", []string{"Docs"})
	testkit.NewCheck(t).True(err != nil)
	folder := t.TempDir()
	file := filepath.Join(folder, "server.json")
	os.WriteFile(file, []byte(`{"shared_drives":[]}`), 0o600)
	t.Setenv("WHARF_CONFIG", file)
	var missing *problem.NotFound
	_, err = places.OpenShareSettings().Look(person("ada"), "mine-0123456789abcdef", []string{"Docs"})
	testkit.NewCheck(t).True(errors.As(err, &missing))
}
