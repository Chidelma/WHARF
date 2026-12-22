import (
	"fmt"
	"os"

	"wharf/buckets"
)

// @Schedule({"fixedDelaySeconds":60,"initialDelaySeconds":5})
type Handler struct{}

func (worker *Handler) POST() {
	board, err := buckets.OpenBucketBoard()
	worker.report(err)
	board.Refresh()
}

func (worker *Handler) report(failure error) {
	if failure != nil {
		fmt.Fprintln(os.Stderr, "wharf: account buckets: "+failure.Error())
	}
}
