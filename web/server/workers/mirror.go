import (
	"context"

	"wharf/mirrors"
)

// @Job({"mostseconds":86400,"mostatonce":4,"mostwaiting":0})
type Handler struct{}

func (job *Handler) POST(input MirrorRun) error {
	board, err := mirrors.OpenMirrorBoard()
	if err != nil {
		return err
	}
	return board.Run(context.Background(), input.Id)
}
