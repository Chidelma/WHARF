package sharing_test

import (
	"errors"
	"strconv"
	"strings"
	"testing"

	"wharf/accounts"
	"wharf/problem"
	"wharf/sharing"
	"wharf/testkit"
)

func threePeople() accounts.AccountBook {
	return accounts.AccountBook{Accounts: []accounts.Account{{Name: "ada"}, {Name: "Bea"}, {Name: "cy"}}}
}

func manyPaths(count int) []string {
	paths := []string{}
	for index := 0; index < count; index++ {
		paths = append(paths, "item "+strconv.Itoa(index))
	}
	return paths
}

func TestSharingPathsAreSortedOnceEach(t *testing.T) {
	paths, err := sharing.SharingPaths{}.Check([]string{"b", "a", "b"})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("a,b", strings.Join(paths, ","))
}

func TestNoSharingPathsIsABadPath(t *testing.T) {
	var bad *problem.BadRequest
	_, err := sharing.SharingPaths{}.Check(nil)
	testkit.NewCheck(t).True(errors.As(err, &bad))
}

func TestTooManySharingPathsAreRefused(t *testing.T) {
	var refused *problem.Unopened
	_, err := sharing.SharingPaths{}.Check(manyPaths(10001))
	testkit.NewCheck(t).True(errors.As(err, &refused))
	testkit.NewCheck(t).Equal("Share at most 10000 items at once", refused.Message)
	_, err = sharing.SharingPaths{}.Check(manyPaths(10000))
	testkit.NewCheck(t).NoError(err)
}

func TestOnlyViewAndEditAreLevels(t *testing.T) {
	var refused *problem.Unopened
	good := sharing.ShareChoice{Everyone: level("view"), People: map[string]string{"Bea": "edit"}}
	testkit.NewCheck(t).NoError(good.CheckLevels())
	testkit.NewCheck(t).NoError(sharing.ShareChoice{}.CheckLevels())
	everyone := sharing.ShareChoice{Everyone: level("owner")}
	testkit.NewCheck(t).True(errors.As(everyone.CheckLevels(), &refused))
	person := sharing.ShareChoice{People: map[string]string{"Bea": ""}}
	testkit.NewCheck(t).True(errors.As(person.CheckLevels(), &refused))
}

func TestChosenPeopleBecomeKeys(t *testing.T) {
	keys, err := sharing.ShareChoice{People: map[string]string{"Bea": "edit", "CY": "view"}}.Keys(threePeople())
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("edit view", keys["bea"]+" "+keys["cy"])
}

func TestAStrangerCannotBeChosen(t *testing.T) {
	var bad *problem.BadRequest
	_, err := sharing.ShareChoice{People: map[string]string{"dan": "edit"}}.Keys(threePeople())
	testkit.NewCheck(t).True(errors.As(err, &bad))
	testkit.NewCheck(t).Equal("There is no account with this name", bad.Message)
}

func TestChoicesCompareLevelsAndPeople(t *testing.T) {
	plain := sharing.ShareChoice{People: map[string]string{}}
	testkit.NewCheck(t).True(plain.Same(sharing.ShareChoice{}))
	testkit.NewCheck(t).True(!plain.Same(sharing.ShareChoice{Everyone: level("view")}))
	testkit.NewCheck(t).True(sharing.ShareChoice{Everyone: level("view")}.Same(sharing.ShareChoice{Everyone: level("view")}))
	testkit.NewCheck(t).True(!sharing.ShareChoice{Everyone: level("view")}.Same(sharing.ShareChoice{Everyone: level("edit")}))
	testkit.NewCheck(t).True(!plain.Same(sharing.ShareChoice{People: map[string]string{"bea": "view"}}))
}

func viewBook() sharing.ShareBook {
	return sharing.ShareBook{Shares: []sharing.Share{
		{Id: "1", Label: "Docs", Place: sharing.NewSharePlace("ada", "k", "Docs"), People: map[string]string{"bea": "edit", "gone": "view"}},
		{Id: "2", Label: "Note", Place: sharing.NewSharePlace("ada", "k", "note.txt"), Everyone: level("view")},
	}}
}

func TestAViewShowsFullNamesWithoutTheOwner(t *testing.T) {
	view := sharing.NewSharingViews(viewBook(), threePeople()).Of([]sharing.SharePlace{sharing.NewSharePlace("ADA", "k", "Docs")})
	testkit.NewCheck(t).True(view.Everyone == nil && !view.Mixed)
	testkit.NewCheck(t).True(len(view.People) == 1)
	testkit.NewCheck(t).Equal("edit", view.People["Bea"])
	testkit.NewCheck(t).Equal("Bea,cy", strings.Join(view.Names, ","))
}

func TestAViewOfAnUnsharedItemIsEmpty(t *testing.T) {
	view := sharing.NewSharingViews(viewBook(), threePeople()).Of([]sharing.SharePlace{sharing.NewSharePlace("ada", "k", "Other")})
	testkit.NewCheck(t).True(view.Everyone == nil && view.People != nil && len(view.People) == 0)
}

func TestAViewOfDifferentItemsIsMixed(t *testing.T) {
	chosen := []sharing.SharePlace{sharing.NewSharePlace("ada", "k", "Docs"), sharing.NewSharePlace("ada", "k", "note.txt")}
	view := sharing.NewSharingViews(viewBook(), threePeople()).Of(chosen)
	testkit.NewCheck(t).True(view.Mixed && view.Everyone == nil && len(view.People) == 0)
	testkit.NewCheck(t).True(len(view.Names) == 2)
}

func TestSettingSharesKeepsIdsAndPicksFreeLabels(t *testing.T) {
	_, folder, _, key := keeperSetUp(t, tripShares())
	err := sharing.NewShareFile(folder).Change(func(book sharing.ShareChanges) {
		chosen := []sharing.SharePlace{
			sharing.NewSharePlace("ada", key, "Docs"),
			sharing.NewSharePlace("ada", key, "Other/Docs"),
		}
		book.SetAll(chosen, level("view"), map[string]string{"ada": "edit", "cy": "view"})
	})
	testkit.NewCheck(t).NoError(err)
	text := shareText(t, folder)
	testkit.NewCheck(t).True(strings.HasPrefix(text, "1:Trip@ada/Docs/Trip 3:Other@bea/Docs 2:Docs@ada/Docs "))
	testkit.NewCheck(t).True(strings.HasSuffix(text, ":Docs 2@ada/Other/Docs"))
	book, _ := sharing.ShareBook{}.Load(folder)
	docs, found := book.At(sharing.NewSharePlace("ada", key, "Docs"))
	testkit.NewCheck(t).True(found && *docs.Everyone == "view")
	testkit.NewCheck(t).Equal("view", docs.People["cy"])
	testkit.NewCheck(t).True(len(docs.People) == 1)
	_, found = book.At(sharing.NewSharePlace("ada", key, "Nope"))
	testkit.NewCheck(t).True(!found)
}

func TestSettingNothingStopsSharing(t *testing.T) {
	_, folder, _, key := keeperSetUp(t, tripShares())
	err := sharing.NewShareFile(folder).Change(func(book sharing.ShareChanges) {
		book.SetAll([]sharing.SharePlace{sharing.NewSharePlace("ada", key, "Docs")}, nil, map[string]string{"ada": "edit"})
	})
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("1:Trip@ada/Docs/Trip 3:Other@bea/Docs", shareText(t, folder))
}
