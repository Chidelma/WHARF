package problem

type Unopened struct {
	Message string
}

func (failure *Unopened) Error() string {
	return failure.Message
}
