package preview_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"wharf/preview"
	"wharf/problem"
	"wharf/testkit"
)

func lossy(text string) string {
	return preview.LossyText{}.Of([]byte(text))
}

func TestGoodTextStaysTheSame(t *testing.T) {
	testkit.NewCheck(t).Equal("h\u00e9llo w\u00f6rld \U0001F600", lossy("h\u00e9llo w\u00f6rld \U0001F600"))
}

func TestBadBytesBecomeOneMarkEach(t *testing.T) {
	testkit.NewCheck(t).Equal("caf\uFFFD \uFFFD\uFFFD end \uFFFD x \uFFFD", lossy("caf\xe9 \xff\xfe end \xe2\x82 x \xf0\x9f\x98"))
}

func TestAnOverlongStartIsTwoMarks(t *testing.T) {
	testkit.NewCheck(t).Equal("\uFFFD\uFFFD", lossy("\xe0\x80"))
}

func TestASurrogateIsThreeMarks(t *testing.T) {
	testkit.NewCheck(t).Equal("\uFFFD\uFFFD\uFFFD", lossy("\xed\xa0\x80"))
}

func TestATooHighLetterIsTwoMarks(t *testing.T) {
	testkit.NewCheck(t).Equal("\uFFFD\uFFFD", lossy("\xf4\x90"))
}

func TestAnUnusedStartIsOneMark(t *testing.T) {
	testkit.NewCheck(t).Equal("\uFFFD\uFFFDa", lossy("\xc0\xafa"))
}

func TestACutTwoByteLetterIsOneMark(t *testing.T) {
	testkit.NewCheck(t).Equal("\uFFFDa", lossy("\xc3a"))
}

func TestTheTextReaderReadsAFile(t *testing.T) {
	path := filepath.Join(t.TempDir(), "a.txt")
	os.WriteFile(path, []byte("hello"), 0o644)
	view, err := preview.TextReader{}.Read(path)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("hello", view.Text)
	testkit.NewCheck(t).True(!view.Truncated && view.SizeBytes == 5)
}

func TestALongFileIsCut(t *testing.T) {
	path := filepath.Join(t.TempDir(), "big.log")
	os.WriteFile(path, []byte(strings.Repeat("x", 300000)), 0o644)
	view, _ := preview.TextReader{}.Read(path)
	testkit.NewCheck(t).True(view.Truncated && len(view.Text) == 262144 && view.SizeBytes == 300000)
}

func unreadable(err error) bool {
	var failure *problem.Unreadable
	return errors.As(err, &failure)
}

func TestAMissingFileIsUnreadable(t *testing.T) {
	_, err := preview.TextReader{}.Read(filepath.Join(t.TempDir(), "none.txt"))
	testkit.NewCheck(t).True(unreadable(err))
}

func TestAFileWithoutRightsIsUnreadable(t *testing.T) {
	path := filepath.Join(t.TempDir(), "closed.txt")
	os.WriteFile(path, []byte("no"), 0o000)
	_, err := preview.TextReader{}.Read(path)
	testkit.NewCheck(t).True(unreadable(err))
}

func TestAFolderIsUnreadableAsText(t *testing.T) {
	_, err := preview.TextReader{}.Read(t.TempDir())
	testkit.NewCheck(t).True(unreadable(err))
}

func TestTheFileRootDropsTheFirstSlash(t *testing.T) {
	testkit.NewCheck(t).Equal("Volumes/Photos/a.jpg", preview.FileRoot{}.Inside("/Volumes/Photos/a.jpg", nil))
}

func TestTheFileRootGivesNothingAfterAFailure(t *testing.T) {
	testkit.NewCheck(t).Equal("", preview.FileRoot{}.Inside("/Volumes/Photos/a.jpg", errors.New("no")))
}
