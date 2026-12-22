import "wharf/apps"

// @RequestRoute("/api/settings/apps")
// @Allow(Admin)
type AppsController struct{}

// @GetRoute
func (controller *AppsController) GetApps() (AppReport, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppReport{}, err
	}
	report, err := board.Report()
	return AppReport{report}, err
}

// @PostRoute
func (controller *AppsController) PostApps(
	// @FromBody
	request AppRequest) (AppKeyView, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppKeyView{}, err
	}
	key, err := board.Add(request.Name, request.Drive, request.Allow)
	return AppKeyView{key}, err
}

// @PostRoute("/{name}/key")
func (controller *AppsController) PostKey(
	// @FromPath
	name string) (AppKeyView, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppKeyView{}, err
	}
	key, err := board.RenewKey(name)
	return AppKeyView{key}, err
}

// @PostRoute("/{name}/keys")
func (controller *AppsController) PostKeys(
	// @FromPath
	name string,
	// @FromBody
	request KeyRequest) (AppKeyView, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppKeyView{}, err
	}
	key, err := board.AddKey(name, request.Name, apps.KeyLimit{Prefix: request.Prefix, ReadOnly: request.ReadOnly})
	return AppKeyView{key}, err
}

// @DeleteRoute("/{name}/keys/{key}")
func (controller *AppsController) DeleteKey(
	// @FromPath
	name string,
	// @FromPath
	key string) (AppReport, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppReport{}, err
	}
	report, err := board.RemoveKey(name, key)
	return AppReport{report}, err
}

// @PostRoute("/{name}/limits")
func (controller *AppsController) PostLimits(
	// @FromPath
	name string,
	// @FromBody
	limits AppLimits) (AppReport, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppReport{}, err
	}
	report, err := board.SetLimits(name, limits.FileBytes, limits.SpaceBytes)
	return AppReport{report}, err
}

// @PostRoute("/{name}/allow")
func (controller *AppsController) PostAllow(
	// @FromPath
	name string,
	// @FromBody
	chosen AppAllow) (AppReport, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppReport{}, err
	}
	report, err := board.SetAllow(name, chosen.Allow)
	return AppReport{report}, err
}

// @DeleteRoute("/{name}")
func (controller *AppsController) DeleteApp(
	// @FromPath
	name string) (AppReport, error) {
	board, err := apps.OpenAppBoard()
	if err != nil {
		return AppReport{}, err
	}
	report, err := board.Remove(name)
	return AppReport{report}, err
}
