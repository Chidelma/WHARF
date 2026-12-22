package problem

type Unauthorized struct {
	Message string
}

func (failure *Unauthorized) Error() string {
	return failure.Message
}
