import "wharf/people"

// @RequestRoute("/api/settings")
// @Allow(Admin)
type PeopleController struct{}

// @GetRoute
func (controller *PeopleController) GetSettings() (PeopleReport, error) {
	return controller.answer(people.Board.Report)
}

// @PostRoute("/drives/{id}")
func (controller *PeopleController) PostDrive(
	// @FromPath
	id string,
	// @FromBody
	request PeopleDriveRequest) (PeopleReport, error) {
	return controller.answer(func(board people.Board) (people.Report, error) {
		return board.SetDrive(id, request.Open)
	})
}

// @PostRoute("/limits")
func (controller *PeopleController) PostLimits(
	// @FromBody
	request PeopleLimitsRequest) (PeopleReport, error) {
	return controller.answer(func(board people.Board) (people.Report, error) {
		return board.SetLimits(request.FileBytes)
	})
}

// @PostRoute("/people/{id}/admin")
func (controller *PeopleController) PostAdmin(
	// @FromPath
	id string,
	// @FromBody
	request AdminRequest) (PeopleReport, error) {
	return controller.answer(func(board people.Board) (people.Report, error) {
		return board.SetAdmin(id, request.Admin)
	})
}

// @DeleteRoute("/people/{id}")
func (controller *PeopleController) DeletePerson(
	// @FromPath
	id string) (PeopleReport, error) {
	return controller.answer(func(board people.Board) (people.Report, error) {
		return board.Remove(id)
	})
}

func (controller *PeopleController) answer(ask func(people.Board) (people.Report, error)) (PeopleReport, error) {
	board, err := people.OpenBoard()
	if err != nil {
		return PeopleReport{}, err
	}
	report, err := ask(board)
	return PeopleReport{report}, err
}
