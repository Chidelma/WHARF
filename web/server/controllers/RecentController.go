import (
	"wharf/places"
	"wharf/search"
)

// @RequestRoute("/api/recent")
// @Allow(Person, Admin)
type RecentController struct{}

// @GetRoute
func (controller *RecentController) GetRecent(
	// @FromIdentity
	identity Identity,
	// @FromQuery
	drive string) ([]RecentFile, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return nil, err
	}
	files, err := found.Searching().Recent(controller.visitorOf(identity), drive)
	return controller.listOf(files), err
}

func (controller *RecentController) visitorOf(identity Identity) places.Visitor {
	return places.Visitor{Name: identity.Name, Roles: identity.Roles}
}

func (controller *RecentController) listOf(files []search.RecentFile) []RecentFile {
	listed := make([]RecentFile, 0, len(files))
	for _, file := range files {
		listed = append(listed, RecentFile{RecentFile: file})
	}
	return listed
}
