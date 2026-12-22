package zips

import (
	"archive/zip"
	"io"
	"net/http"
	"slices"
	"strings"

	"wharf/preview"
)

type ZipAnswer struct{}

func (ZipAnswer) topName() string {
	return "drive"
}

func (ZipAnswer) extension() string {
	return ".zip"
}

func (answers ZipAnswer) Of(path string, write func(ZipEntry) error) *http.Response {
	headers := preview.FileHeaders{}.Archive(answers.nameOf(path) + answers.extension())
	return preview.StreamedAnswer{}.Of(http.StatusOK, headers, -1, answers.writing(write))
}

func (ZipAnswer) writing(write func(ZipEntry) error) func(io.Writer) error {
	return func(out io.Writer) error {
		writer := zip.NewWriter(out)
		if err := write(NewZipEntry(writer)); err != nil {
			return err
		}
		return writer.Close()
	}
}

func (answers ZipAnswer) nameOf(path string) string {
	parts := strings.FieldsFunc(path, answers.slash)
	return slices.Concat([]string{answers.topName()}, parts)[len(parts)]
}

func (ZipAnswer) slash(letter rune) bool {
	return letter == '/'
}
