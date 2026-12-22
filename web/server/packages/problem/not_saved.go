package problem

type NotSaved struct {
	Message string
}

func (failure *NotSaved) Error() string {
	return failure.Message
}
