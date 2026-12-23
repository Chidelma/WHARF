import (
	"net/http"
	"time"

	"wharf/mirrors"
	"wharf/places"
	"wharf/problem"
)

// @RequestRoute("/api/mirrors")
type MirrorsController struct{}

// @GetRoute
// @Allow(Admin)
func (controller *MirrorsController) GetMirrors() (MirrorList, error) {
	return controller.after(func(mirrors.MirrorBoard) error { return nil })
}

// @GetRoute("/watch")
// @Allow(Person, Admin)
func (controller *MirrorsController) GetWatch(
	// @FromIdentity
	identity Identity) (*http.Response, error) {
	news := mirrors.NewMirrorNews(controller.newsFor(places.Visitor{Roles: identity.Roles}), time.Sleep)
	return news.Answer(), nil
}

// @PostRoute
// @Allow(Admin)
func (controller *MirrorsController) PostMirrors(
	// @FromBody
	form MirrorForm) (MirrorList, error) {
	return controller.after(func(board mirrors.MirrorBoard) error { return board.Add(form.Drive, form.Bucket) })
}

// @DeleteRoute("/{id}")
// @Allow(Admin)
func (controller *MirrorsController) DeleteMirror(
	// @FromPath
	id string) (MirrorList, error) {
	return controller.after(func(board mirrors.MirrorBoard) error { return board.Remove(id) })
}

// @PostRoute("/{id}/sync")
// @Allow(Admin)
func (controller *MirrorsController) PostSync(
	// @FromPath
	id string) (MirrorList, error) {
	return controller.asked(id, mirrors.Wishes{}.Sync())
}

// @PostRoute("/{id}/allow-deletes")
// @Allow(Admin)
func (controller *MirrorsController) PostAllowDeletes(
	// @FromPath
	id string) (MirrorList, error) {
	return controller.asked(id, mirrors.Wishes{}.AllowDeletes())
}

// @PostRoute("/{id}/use-drive")
// @Allow(Admin)
func (controller *MirrorsController) PostUseDrive(
	// @FromPath
	id string) (MirrorList, error) {
	return controller.asked(id, mirrors.Wishes{}.UseDrive())
}

// @PostRoute("/{id}/pause")
// @Allow(Admin)
func (controller *MirrorsController) PostPause(
	// @FromPath
	id string,
	// @FromBody
	request PauseRequest) (MirrorList, error) {
	return controller.after(func(board mirrors.MirrorBoard) error { return board.Pause(id, request.Paused) })
}

// @PostRoute("/{id}/restore")
// @Allow(Admin)
func (controller *MirrorsController) PostRestore(
	// @FromPath
	id string,
	// @FromBody
	form MirrorRestoreForm) (MirrorList, error) {
	return controller.after(func(board mirrors.MirrorBoard) error { return board.Restore(id, form.Drive) })
}

func (controller *MirrorsController) newsFor(visitor places.Visitor) func() (mirrors.MirrorList, error) {
	if !visitor.IsAdmin() {
		return func() (mirrors.MirrorList, error) { return mirrors.MirrorList{}, problem.Messages{}.AdminOnly() }
	}
	return controller.current
}

func (controller *MirrorsController) current() (mirrors.MirrorList, error) {
	board, err := mirrors.OpenMirrorBoard()
	if err != nil {
		return mirrors.MirrorList{}, err
	}
	return board.List()
}

func (controller *MirrorsController) asked(id string, wish string) (MirrorList, error) {
	return controller.after(func(board mirrors.MirrorBoard) error { return board.Ask(id, wish) })
}

func (controller *MirrorsController) after(work func(mirrors.MirrorBoard) error) (MirrorList, error) {
	board, err := mirrors.OpenMirrorBoard()
	if err != nil {
		return MirrorList{}, err
	}
	err = work(board)
	if err != nil {
		return MirrorList{}, err
	}
	found, err := board.List()
	return MirrorList{found}, err
}
