package problem

type Conflict struct {
	Message string
	Clashes []string
}

func (failure *Conflict) Error() string {
	return failure.Message
}
