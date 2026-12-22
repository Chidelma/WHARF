import (
	"wharf/drives"
	"wharf/places"
)

// @RequestRoute("/api/drives")
// @SignedIn
type DrivesController struct{}

// @GetRoute
func (controller *DrivesController) GetDrives(
	// @FromIdentity
	identity Identity) ([]DriveView, error) {
	found, err := places.FromEnvironment()
	return controller.views(found.Drives(identity.Roles)), err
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
	view, err := found.Items(identity.Roles, id, controller.pathOf(path))
	return FolderView{FolderView: view}, err
}

func (controller *DrivesController) views(found []drives.DriveView) []DriveView {
	views := make([]DriveView, 0, len(found))
	for _, view := range found {
		views = append(views, DriveView{DriveView: view})
	}
	return views
}

func (controller *DrivesController) pathOf(path *string) string {
	if path == nil {
		return ""
	}
	return *path
}
