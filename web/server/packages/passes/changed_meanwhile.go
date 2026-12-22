package passes

type changedMeanwhile struct{}

func (changedMeanwhile) Error() string {
	return "it changed while Wharf was syncing it; the next pass will sync it"
}
