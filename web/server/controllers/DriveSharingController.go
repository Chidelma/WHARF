import "wharf/places"

// @RequestRoute("/api/drives")
// @Allow(Person, Admin)
type DriveSharingController struct{}

// @PostRoute("/{id}/share")
func (controller *DriveSharingController) PostShare(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request ShareRequest) error {
	found, err := places.FromEnvironment()
	if err != nil {
		return err
	}
	return found.DriveSharing().Share(controller.visitorOf(identity), id, request.Access)
}

// @DeleteRoute("/{id}/share")
func (controller *DriveSharingController) DeleteShare(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string) error {
	found, err := places.FromEnvironment()
	if err != nil {
		return err
	}
	return found.DriveSharing().Stop(controller.visitorOf(identity), id)
}

func (controller *DriveSharingController) visitorOf(identity Identity) places.Visitor {
	return places.Visitor{Name: identity.Name, Roles: identity.Roles}
}
