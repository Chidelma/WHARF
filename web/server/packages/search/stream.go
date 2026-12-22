package search

import (
	"encoding/json"
	"io"
	"net/http"

	"wharf/preview"
)

type Stream struct{}

func (stream Stream) Answer(query Query, start Start) *http.Response {
	headers := http.Header{"Content-Type": {"text/event-stream"}, "Cache-Control": {"no-cache"}}
	return preview.StreamedAnswer{}.Of(http.StatusOK, headers, -1, stream.writing(query, start))
}

func (stream Stream) writing(query Query, start Start) func(io.Writer) error {
	return func(out io.Writer) error {
		walk := NewWalk(query, start, UsualLimits(), func(hit Hit) error { return stream.event(out, "found", hit) })
		if err := walk.Run(); err != nil {
			return err
		}
		return stream.event(out, "end", struct{}{})
	}
}

func (Stream) event(out io.Writer, name string, data any) error {
	text, err := json.Marshal(data)
	if err != nil {
		return err
	}
	_, err = io.WriteString(out, "event: "+name+"\ndata: "+string(text)+"\n\n")
	return err
}
