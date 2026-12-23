import (
	"wharf/places"
	"wharf/sharing"
)

// @RequestRoute("/api/drives")
// @Allow(Person, Admin)
type SharingController struct{}

// @GetRoute("/{id}/sharing")
func (controller *SharingController) GetSharing(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromQuery
	path *string) (SharingView, error) {
	return controller.PostSharingLook(identity, id, SharingLook{Paths: []string{controller.pathOf(path)}})
}

// @PostRoute("/{id}/sharing")
func (controller *SharingController) PostSharing(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request SharingRequest) (SharingView, error) {
	many := SharingManyRequest{Paths: []string{request.Path}, Everyone: request.Everyone, People: request.People}
	return controller.PostSharingMany(identity, id, many)
}

// @PostRoute("/{id}/sharing/look")
func (controller *SharingController) PostSharingLook(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request SharingLook) (SharingView, error) {
	view, err := places.OpenShareSettings().Look(controller.visitorOf(identity), id, request.Paths)
	return SharingView{SharingView: view}, err
}

// @PostRoute("/{id}/sharing/many")
func (controller *SharingController) PostSharingMany(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request SharingManyRequest) (SharingView, error) {
	choice := sharing.ShareChoice{Everyone: request.Everyone, People: request.People}
	view, err := places.OpenShareSettings().SaveMany(controller.visitorOf(identity), id, request.Paths, choice)
	return SharingView{SharingView: view}, err
}

func (controller *SharingController) visitorOf(identity Identity) places.Visitor {
	return places.Visitor{Name: identity.Name, Roles: identity.Roles}
}

func (controller *SharingController) pathOf(path *string) string {
	if path == nil {
		return ""
	}
	return *path
}
