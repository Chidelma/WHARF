import "wharf/people"

// @RequestRoute("/api/settings/network")
// @Allow(Admin)
type NetworkController struct{}

// @GetRoute
func (controller *NetworkController) GetNetwork() (NetworkReport, error) {
	return controller.answer(people.NetworkBoard.Report)
}

// @PostRoute
func (controller *NetworkController) PostNetwork(
	// @FromBody
	request NetworkRequest) (NetworkReport, error) {
	return controller.answer(func(board people.NetworkBoard) (people.NetworkReport, error) {
		return board.Save(request.Header, request.Proxies)
	})
}

// @DeleteRoute
func (controller *NetworkController) DeleteNetwork() (NetworkReport, error) {
	return controller.answer(people.NetworkBoard.Remove)
}

func (controller *NetworkController) answer(ask func(people.NetworkBoard) (people.NetworkReport, error)) (NetworkReport, error) {
	board, err := people.OpenNetworkBoard()
	if err != nil {
		return NetworkReport{}, err
	}
	report, err := ask(board)
	return NetworkReport{report}, err
}
