package places

import (
	"errors"
	"os"
	"path"
	"strings"

	"wharf/changes"
	"wharf/containers"
	"wharf/problem"
	"wharf/settings"
	"wharf/uploads"
)

type Uploading struct {
	writes Writes
	limits settings.PeopleLimits
}

func (places Places) Uploading() Uploading {
	return Uploading{writes: places.Writes(), limits: places.catalog.Limits()}
}

func (uploading Uploading) Clashes(visitor Visitor, id string, start uploads.UploadStart) (bool, error) {
	upload, _, err := uploading.open(visitor, id, start)
	return err == nil && upload.Clashes(), err
}

func (uploading Uploading) Save(visitor Visitor, id string, start uploads.UploadStart, sent UploadedFile) ([]string, error) {
	rule, err := uploading.ruleFor(id, start.Path, sent.Clash)
	if err != nil {
		return nil, err
	}
	upload, spot, err := uploading.open(visitor, id, start)
	if err != nil {
		return nil, err
	}
	err = uploading.writes.Keeper().NewAt(spot.Full())
	if err != nil {
		return nil, err
	}
	saved, err := upload.Save(sent.File, rule)
	uploading.writes.Noted(spot.Root)
	return saved, err
}

func (uploading Uploading) open(visitor Visitor, id string, start uploads.UploadStart) (uploads.Upload, containers.Spot, error) {
	spot, err := uploading.spotOf(visitor, id, start)
	if err != nil {
		return uploads.Upload{}, spot, err
	}
	err = uploading.checkLimit(id, start.Size)
	if err != nil {
		return uploads.Upload{}, spot, err
	}
	start.Path, start.Name = uploading.folderAndName(spot.Path())
	upload, err := uploads.OpenUpload(spot.Root, start)
	return upload, spot, err
}

func (uploading Uploading) spotOf(visitor Visitor, id string, start uploads.UploadStart) (containers.Spot, error) {
	err := changes.ItemName{}.Check(start.Name)
	if err != nil {
		return containers.Spot{}, err
	}
	spot, err := uploading.writes.Write(visitor, id, uploading.joined(start.Path, start.Name))
	if uploading.isSharedList(id, start.Path) {
		return uploading.newVersion(spot, err)
	}
	return spot, err
}

func (uploading Uploading) newVersion(spot containers.Spot, err error) (containers.Spot, error) {
	var missing *problem.NotFound
	if errors.As(err, &missing) {
		return spot, problem.Messages{}.OpenFirst()
	}
	if err != nil {
		return spot, err
	}
	return spot, uploading.onlyAFile(spot.Full())
}

func (Uploading) onlyAFile(full string) error {
	info, err := os.Stat(full)
	if err != nil || !info.Mode().IsRegular() {
		return problem.Messages{}.OpenFirst()
	}
	return nil
}

func (uploading Uploading) ruleFor(id string, folder string, asked uploads.ClashRule) (uploads.ClashRule, error) {
	rule, err := asked.Known()
	if err != nil {
		return "", err
	}
	return rule, uploading.checkVersion(rule == rule.KeepBoth() && uploading.isSharedList(id, folder))
}

func (Uploading) checkVersion(second bool) error {
	if second {
		return problem.Messages{}.OneVersion()
	}
	return nil
}

func (uploading Uploading) isSharedList(id string, folder string) bool {
	return folder == "" && uploading.isShared(id)
}

func (uploading Uploading) isShared(id string) bool {
	return strings.HasPrefix(id, uploading.writes.places.sharedPrefix())
}

func (uploading Uploading) checkLimit(id string, size uint64) error {
	personal := uploading.writes.IsVault(id) || uploading.isShared(id)
	if personal && !uploading.limits.Allows(size) {
		return problem.Messages{}.FileTooLarge(uploads.SizeText{}.Of(size), uploads.SizeText{}.Of(*uploading.limits.FileBytes))
	}
	return nil
}

func (Uploading) joined(folder string, name string) string {
	if folder == "" {
		return name
	}
	return folder + "/" + name
}

func (Uploading) folderAndName(full string) (string, string) {
	folder, name := path.Split(full)
	return strings.TrimSuffix(folder, "/"), name
}
