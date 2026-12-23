package problem

type TooMany struct {
	Message string
}

func (failure *TooMany) Error() string {
	return failure.Message
}
