package problem

type BadGateway struct {
	Message string
}

func (failure *BadGateway) Error() string {
	return failure.Message
}
