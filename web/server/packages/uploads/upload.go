package uploads

import (
	"context"
	"encoding/hex"
	"errors"
	"os"
	"strings"
	"time"

	"wharf/changes"
	"wharf/problem"
)

type Upload struct {
	root     changes.DriveRoot
	target   changes.ItemPath
	start    UploadStart
	patience time.Duration
}

func OpenUpload(root string, start UploadStart) (Upload, error) {
	err := Upload{}.checkHash(start.Sha256)
	if err != nil {
		return Upload{}, err
	}
	drive, err := changes.OpenDriveRoot(root)
	if err != nil {
		return Upload{}, err
	}
	target, err := drive.NewItem(start.Path, start.Name)
	return Upload{root: drive, target: target, start: start, patience: Upload{}.usualPatience()}, changes.Failure{}.Of(err)
}

func (Upload) hashLength() int {
	return 64
}

func (Upload) usualPatience() time.Duration {
	return 280 * time.Second
}

func (upload Upload) WithPatience(patience time.Duration) Upload {
	upload.patience = patience
	return upload
}

func (upload Upload) Clashes() bool {
	_, err := os.Lstat(upload.target.Full())
	return err == nil
}

func (upload Upload) Save(staged string, rule ClashRule) ([]string, error) {
	err := upload.checkSize(staged)
	if err != nil {
		return nil, err
	}
	wanted, err := upload.wanted(rule)
	if err != nil {
		return nil, err
	}
	return upload.saveWhen(wanted, staged, rule)
}

func (upload Upload) checkHash(hash string) error {
	_, err := hex.DecodeString(hash)
	if err != nil || len(hash) != upload.hashLength() || strings.ToLower(hash) != hash {
		return problem.Messages{}.WrongHash()
	}
	return nil
}

func (upload Upload) checkSize(staged string) error {
	info, err := os.Stat(staged)
	if err != nil {
		return changes.Failure{}.Of(err)
	}
	return upload.compareSize(uint64(info.Size()))
}

func (upload Upload) compareSize(size uint64) error {
	switch {
	case size < upload.start.Size:
		return problem.Messages{}.UploadNotComplete()
	case size > upload.start.Size:
		return problem.Messages{}.UploadTooLong()
	}
	return nil
}

func (upload Upload) wanted(rule ClashRule) (bool, error) {
	switch {
	case !upload.Clashes():
		return true, nil
	case rule == rule.Ask():
		return false, problem.Messages{}.Clash([]string{upload.start.Name})
	}
	return rule != rule.Skip(), nil
}

func (upload Upload) saveWhen(wanted bool, staged string, rule ClashRule) ([]string, error) {
	if !wanted {
		return []string{}, nil
	}
	return upload.saveThrough(newPartFile(upload.target.Parent), staged, rule)
}

func (upload Upload) saveThrough(part partFile, staged string, rule ClashRule) ([]string, error) {
	defer part.Remove()
	err := upload.fill(part, staged)
	if err != nil {
		return nil, err
	}
	wanted, err := upload.wanted(rule)
	if err != nil {
		return nil, err
	}
	return upload.placeWhen(wanted, part, rule)
}

func (upload Upload) fill(part partFile, staged string) error {
	ctx, stop := context.WithTimeout(context.Background(), upload.patience)
	defer stop()
	hash, err := part.Fill(ctx, staged)
	return upload.checkFilled(hash, err)
}

func (upload Upload) checkFilled(hash string, err error) error {
	switch {
	case errors.Is(err, context.DeadlineExceeded):
		return problem.Messages{}.UploadTooSlow()
	case err != nil:
		return changes.Failure{}.Of(err)
	case hash != upload.start.Sha256:
		return problem.Messages{}.WrongHash()
	}
	return nil
}

func (upload Upload) placeWhen(wanted bool, part partFile, rule ClashRule) ([]string, error) {
	if !wanted {
		return []string{}, nil
	}
	name, err := upload.freeName(rule)
	if err != nil {
		return nil, changes.Failure{}.Of(err)
	}
	return []string{name}, changes.Failure{}.Of(part.MoveTo(name))
}

func (upload Upload) freeName(rule ClashRule) (string, error) {
	switch {
	case !upload.Clashes():
		return upload.start.Name, nil
	case rule == rule.KeepBoth():
		return changes.FreeName{}.InFolder(upload.target.Parent, upload.start.Name), nil
	}
	_, err := changes.OpenTrashBin(upload.root).Put(upload.target, uint64(time.Now().Unix()))
	return upload.start.Name, err
}
