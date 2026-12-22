package problem

type Unreadable struct {
	Message string
}

func (failure *Unreadable) Error() string {
	return failure.Message
}
