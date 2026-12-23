import (
	"net/http"
	"time"

	"wharf/drives"
	"wharf/places"
	"wharf/preview"
)

// @RequestRoute("/api/drives")
// @Allow(Person, Admin)
type DrivesController struct{}

// @GetRoute
func (controller *DrivesController) GetDrives(
	// @FromIdentity
	identity Identity) ([]DriveView, error) {
	found, err := places.FromEnvironment()
	return controller.views(found.Drives(controller.visitorOf(identity))), err
}

// @GetRoute("/{id}/items")
func (controller *DrivesController) GetItems(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromQuery
	path *string) (FolderView, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return FolderView{}, err
	}
	view, err := found.Items(controller.visitorOf(identity), id, controller.pathOf(path))
	return FolderView{FolderView: view}, err
}

// @GetRoute("/{id}/text")
func (controller *DrivesController) GetText(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromQuery
	path *string) (TextView, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return TextView{}, err
	}
	view, err := found.Spots().Text(controller.visitorOf(identity), id, controller.pathOf(path))
	return TextView{TextView: view}, err
}

// @GetRoute("/{id}/file")
func (controller *DrivesController) GetFile(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	request *http.Request) (*http.Response, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return nil, err
	}
	return found.Spots().File(controller.visitorOf(identity), id, request.URL.Query().Get(controller.pathName()), preview.WantedFile{}.From(request))
}

// @GetRoute("/{id}/zip")
func (controller *DrivesController) GetZip(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	request *http.Request) (*http.Response, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return nil, err
	}
	return found.Zipping().Folder(controller.visitorOf(identity), id, request.URL.Query().Get(controller.pathName()))
}

// @PostRoute("/{id}/zip")
func (controller *DrivesController) PostZip(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	request *http.Request) (*http.Response, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return nil, err
	}
	return found.Zipping().Many(controller.visitorOf(identity), id, request.PostFormValue(controller.pathName()), request.PostFormValue("names"))
}

// @GetRoute("/{id}/watch")
func (controller *DrivesController) GetWatch(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromQuery
	path *string) (*http.Response, error) {
	feed, err := places.NewFolderNews(places.FromEnvironment, controller.pathOf(path)).Feed(controller.visitorOf(identity), id, time.Sleep)
	if err != nil {
		return nil, err
	}
	return feed.Answer(), nil
}

// @GetRoute("/{id}/search")
func (controller *DrivesController) GetSearch(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	request *http.Request) (*http.Response, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return nil, err
	}
	return found.Searching().Search(controller.visitorOf(identity), id, request.URL.Query())
}

func (DrivesController) pathName() string {
	return "path"
}

func (controller *DrivesController) views(found []drives.DriveView) []DriveView {
	views := make([]DriveView, 0, len(found))
	for _, view := range found {
		views = append(views, DriveView{DriveView: view})
	}
	return views
}

func (controller *DrivesController) visitorOf(identity Identity) places.Visitor {
	return places.Visitor{Name: identity.Name, Roles: identity.Roles}
}

func (controller *DrivesController) pathOf(path *string) string {
	if path == nil {
		return ""
	}
	return *path
}
