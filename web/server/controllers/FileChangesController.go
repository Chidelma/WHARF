import (
	"wharf/changes"
	"wharf/places"
)

// @RequestRoute("/api/drives")
// @Allow(Person, Admin)
type FileChangesController struct{}

// @PostRoute("/{id}/folders")
func (controller *FileChangesController) PostFolders(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request NameRequest) (PathsAnswer, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return PathsAnswer{}, err
	}
	paths, err := found.Edits().NewFolder(controller.visitorOf(identity), id, request.Path, request.Name)
	return PathsAnswer{Paths: paths}, err
}

// @PostRoute("/{id}/rename")
func (controller *FileChangesController) PostRename(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request NameRequest) (PathsAnswer, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return PathsAnswer{}, err
	}
	paths, err := found.Edits().Rename(controller.visitorOf(identity), id, request.Path, request.Name)
	return PathsAnswer{Paths: paths}, err
}

// @PostRoute("/{id}/trash")
func (controller *FileChangesController) PostTrash(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request PathsRequest) (PathsAnswer, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return PathsAnswer{}, err
	}
	paths, err := found.Edits().Trash(controller.visitorOf(identity), id, request.Paths)
	return PathsAnswer{Paths: paths}, err
}

// @GetRoute("/{id}/trash")
func (controller *FileChangesController) GetTrash(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string) ([]TrashRecord, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return nil, err
	}
	records, err := found.Edits().TrashList(controller.visitorOf(identity), id)
	return controller.recordsOf(records), err
}

// @DeleteRoute("/{id}/trash")
func (controller *FileChangesController) DeleteTrash(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string) error {
	found, err := places.FromEnvironment()
	if err != nil {
		return err
	}
	return found.Edits().EmptyTrash(controller.visitorOf(identity), id)
}

// @PostRoute("/{id}/restore")
func (controller *FileChangesController) PostRestore(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request RestoreRequest) (PathsAnswer, error) {
	found, err := places.FromEnvironment()
	if err != nil {
		return PathsAnswer{}, err
	}
	paths, err := found.Edits().Restore(controller.visitorOf(identity), id, request.Ids)
	return PathsAnswer{Paths: paths}, err
}

func (controller *FileChangesController) recordsOf(found []changes.TrashRecord) []TrashRecord {
	records := make([]TrashRecord, 0, len(found))
	for _, record := range found {
		records = append(records, TrashRecord{TrashRecord: record})
	}
	return records
}

func (controller *FileChangesController) visitorOf(identity Identity) places.Visitor {
	return places.Visitor{Name: identity.Name, Roles: identity.Roles}
}
