import (
	"wharf/amounts"
	"wharf/places"
	"wharf/uploads"
)

// @RequestRoute("/api/drives")
// @Allow(Person, Admin)
type UploadsController struct{}

// @PostRoute("/{id}/uploads/check")
func (controller *UploadsController) PostCheck(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromBody
	request UploadCheck) (UploadState, error) {
	size, err := amounts.ByteCount{}.Of(request.Size)
	if err != nil {
		return UploadState{}, err
	}
	found, err := places.FromEnvironment()
	if err != nil {
		return UploadState{}, err
	}
	start := uploads.UploadStart{Path: request.Path, Name: request.Name, Size: size, Sha256: request.Sha256}
	clash, err := found.Uploading().Clashes(controller.visitorOf(identity), id, start)
	return UploadState{Clash: clash}, err
}

// @PutRoute("/{id}/uploads")
func (controller *UploadsController) PutFile(
	// @FromIdentity
	identity Identity,
	// @FromPath
	id string,
	// @FromQuery
	path string,
	// @FromQuery
	name string,
	// @FromQuery
	size int64,
	// @FromQuery
	sha256 string,
	// @FromQuery
	clash *string,
	// @FromBodyFile
	file string) (PathsAnswer, error) {
	length, err := amounts.ByteCount{}.Of(size)
	if err != nil {
		return PathsAnswer{}, err
	}
	found, err := places.FromEnvironment()
	if err != nil {
		return PathsAnswer{}, err
	}
	start := uploads.UploadStart{Path: path, Name: name, Size: length, Sha256: sha256}
	sent := places.UploadedFile{File: file, Clash: controller.ruleOf(clash)}
	paths, err := found.Uploading().Save(controller.visitorOf(identity), id, start, sent)
	return PathsAnswer{Paths: paths}, err
}

func (controller *UploadsController) ruleOf(clash *string) uploads.ClashRule {
	if clash == nil {
		return ""
	}
	return uploads.ClashRule(*clash)
}

func (controller *UploadsController) visitorOf(identity Identity) places.Visitor {
	return places.Visitor{Name: identity.Name, Roles: identity.Roles}
}
