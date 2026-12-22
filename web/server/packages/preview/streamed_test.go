package preview_test

import (
	"errors"
	"io"
	"net/http"
	"testing"

	"wharf/preview"
	"wharf/testkit"
)

func part(header string) preview.ByteRange {
	return preview.ByteRange{}.Of(header, 10)
}

func shown(header string) string {
	found := part(header)
	if !found.Asked {
		return "whole"
	}
	return found.ContentRange()
}

func TestByteRangesAreReadAsTheRustServerReadsThem(t *testing.T) {
	check := testkit.NewCheck(t)
	check.Equal("bytes 0-3/10", shown("bytes=0-3"))
	check.Equal("bytes 4-9/10", shown("bytes=4-"))
	check.Equal("bytes 4-9/10", shown("bytes=4-999"))
	check.Equal("bytes 7-9/10", shown("bytes=-3"))
	check.Equal("bytes 0-9/10", shown("bytes=-99"))
}

func TestOtherRangesGiveTheWholeFile(t *testing.T) {
	check := testkit.NewCheck(t)
	check.Equal("whole", shown(""))
	check.Equal("whole", shown("items=0-1"))
	check.Equal("whole", shown("bytes=1"))
	check.Equal("whole", shown("bytes=a-3"))
	check.Equal("whole", shown("bytes=0-b"))
	check.Equal("whole", shown("bytes=-x"))
	check.Equal("whole", shown("bytes=0-1,3-4"))
	check.Equal("whole", shown("bytes=5-4"))
	check.Equal("whole", shown("bytes=10-"))
	check.True(part("").Length == 10)
}

func TestAnEmptyFileHasNoRange(t *testing.T) {
	testkit.NewCheck(t).True(!preview.ByteRange{}.Of("bytes=0-", 0).Asked)
	testkit.NewCheck(t).True(!preview.ByteRange{}.Of("bytes=0-0", 0).Asked)
}

func TestAStreamedAnswerSendsWhatIsWritten(t *testing.T) {
	answer := preview.StreamedAnswer{}.Of(http.StatusOK, http.Header{}, -1, func(out io.Writer) error {
		_, err := out.Write([]byte("made while sending"))
		return err
	})
	data, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("made while sending", string(data))
}

func TestAStreamedAnswerThatFailsNeverLooksComplete(t *testing.T) {
	answer := preview.StreamedAnswer{}.Of(http.StatusOK, http.Header{}, -1, func(io.Writer) error {
		return errors.New("the drive is gone")
	})
	_, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).Equal("the drive is gone", err.Error())
}

func TestAnEarlyEndOfTheSourceNeverLooksComplete(t *testing.T) {
	answer := preview.StreamedAnswer{}.Of(http.StatusOK, http.Header{}, -1, func(io.Writer) error {
		return io.EOF
	})
	_, err := io.ReadAll(answer.Body)
	testkit.NewCheck(t).True(errors.Is(err, io.ErrUnexpectedEOF))
}

func TestTheHeadersOfAZipDownload(t *testing.T) {
	headers := preview.FileHeaders{}.Archive("My trip.zip")
	check := testkit.NewCheck(t)
	check.Equal("application/zip", headers.Get("Content-Type"))
	check.Equal("attachment; filename*=UTF-8''My%20trip.zip", headers.Get("Content-Disposition"))
	check.Equal("frame-ancestors 'self'", headers.Get("Content-Security-Policy"))
}
