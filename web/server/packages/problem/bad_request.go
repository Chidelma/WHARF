package problem

type BadRequest struct {
	Message string
}

func (failure *BadRequest) Error() string {
	return failure.Message
}
