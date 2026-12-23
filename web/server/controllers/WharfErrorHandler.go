import "wharf/problem"

// @ErrorHandler
type WharfErrorHandler struct{}

// @HandlesError
// @ResponseStatus(404)
func (handler *WharfErrorHandler) Missing(failure *problem.NotFound) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
// @ResponseStatus(403)
func (handler *WharfErrorHandler) Refused(failure *problem.Forbidden) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
// @ResponseStatus(409)
func (handler *WharfErrorHandler) Clashed(failure *problem.Conflict) ClashMessage {
	return ClashMessage{Message: failure.Message, Clashes: failure.Clashes}
}

// @HandlesError
// @ResponseStatus(500)
func (handler *WharfErrorHandler) CannotRead(failure *problem.Unreadable) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
// @ResponseStatus(401)
func (handler *WharfErrorHandler) SignIn(failure *problem.Unauthorized) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
// @ResponseStatus(502)
func (handler *WharfErrorHandler) StorageRefused(failure *problem.BadGateway) ErrorMessage {
	return ErrorMessage{Message: failure.Error()}
}

// @HandlesError
// @ResponseStatus(400)
func (handler *WharfErrorHandler) NotAllowed(failure *problem.BadRequest) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
// @ResponseStatus(422)
func (handler *WharfErrorHandler) CannotOpen(failure *problem.Unopened) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
// @ResponseStatus(413)
func (handler *WharfErrorHandler) TooBig(failure *problem.TooLarge) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
// @ResponseStatus(429)
func (handler *WharfErrorHandler) TooOften(failure *problem.TooMany) ErrorMessage {
	return ErrorMessage{Message: failure.Message}
}

// @HandlesError
func (handler *WharfErrorHandler) NoVisitor(failure *NotSignedIn) ErrorMessage {
	return ErrorMessage{Message: problem.Messages{}.SignInFirst().Error()}
}

// @HandlesError
func (handler *WharfErrorHandler) NoAdmin(failure *RoleMissing) ErrorMessage {
	return ErrorMessage{Message: problem.Messages{}.AdminOnly().Error()}
}
