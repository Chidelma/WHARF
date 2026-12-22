package preview

import (
	"net/http"
	"os"
	"strings"

	"wharf/problem"
)

type FileAnswer struct{}

func (answers FileAnswer) Of(real string, wanted WantedFile) (*http.Response, error) {
	return answers.Serve(real, FileHeaders{}.Of(real, wanted.Download), answers.requestOf(wanted))
}

func (answers FileAnswer) Serve(real string, header http.Header, request *http.Request) (*http.Response, error) {
	info, err := os.Stat(real)
	if err != nil {
		return nil, answers.unreadable(err)
	}
	file, err := os.Open(real)
	if err != nil {
		return nil, answers.unreadable(err)
	}
	relay := newAnswerRelay(header)
	go answers.serve(relay, file, info, request)
	return <-relay.ready, nil
}

func (FileAnswer) serve(relay *answerRelay, file *os.File, info os.FileInfo, request *http.Request) {
	defer file.Close()
	http.ServeContent(relay, request, info.Name(), info.ModTime(), file)
	relay.Finish()
}

func (answers FileAnswer) requestOf(wanted WantedFile) *http.Request {
	header := http.Header{}
	answers.set(header, "Range", wanted.Range)
	answers.set(header, "If-Modified-Since", wanted.ModifiedSince)
	return &http.Request{Method: http.MethodGet, Header: header}
}

func (FileAnswer) set(header http.Header, name string, value string) {
	if strings.TrimSpace(value) != "" {
		header.Set(name, value)
	}
}

func (FileAnswer) unreadable(err error) error {
	return problem.Messages{}.Unreadable(problem.OsError{}.Text(err))
}
