package settings

import (
	"encoding/json"
	"errors"
	"maps"
	"os"
	"slices"

	"wharf/accounts"
	"wharf/changes"
	"wharf/problem"
)

type SettingsFile struct {
	path string
}

func NewSettingsFile(path string) SettingsFile {
	return SettingsFile{path: path}
}

func (SettingsFile) drivesKey() string {
	return "shared_drives"
}

func (SettingsFile) bucketsKey() string {
	return "connected_buckets"
}

func (SettingsFile) peopleFromKey() string {
	return "people_from"
}

func (SettingsFile) peopleKey() string {
	return "people"
}

func (SettingsFile) peopleDrivesKey() string {
	return "drives"
}

func (SettingsFile) limitsKey() string {
	return "limits"
}

func (file SettingsFile) Share(drive SharedDrive) error {
	return file.change(func(document map[string]json.RawMessage) error {
		return file.placeDrive(document, drive)
	})
}

func (file SettingsFile) StopSharing(path string) error {
	return file.change(func(document map[string]json.RawMessage) error {
		return file.removeDrive(document, path)
	})
}

func (file SettingsFile) OpenForPeople(path string) error {
	return file.change(func(document map[string]json.RawMessage) error {
		placed := file.placeDrive(document, SharedDrive{Path: path, Access: SharedDrive{}.readWrite()})
		opened := file.changePeople(document, func(_ map[string]json.RawMessage, paths []string) []string {
			return append(file.without(paths, func(kept string) bool { return kept == path }), path)
		})
		return errors.Join(placed, opened)
	})
}

func (file SettingsFile) CloseForPeople(closed func(string) bool) error {
	return file.change(func(document map[string]json.RawMessage) error {
		return file.changePeople(document, func(_ map[string]json.RawMessage, paths []string) []string {
			return file.without(paths, closed)
		})
	})
}

func (file SettingsFile) SetLimits(limits PeopleLimits) error {
	return file.change(func(document map[string]json.RawMessage) error {
		return file.changePeople(document, func(people map[string]json.RawMessage, paths []string) []string {
			people[file.limitsKey()] = file.encoded(limits)
			return paths
		})
	})
}

func (SettingsFile) without(paths []string, gone func(string) bool) []string {
	return slices.DeleteFunc(paths, gone)
}

func (file SettingsFile) changePeople(document map[string]json.RawMessage, edit func(map[string]json.RawMessage, []string) []string) error {
	people := map[string]json.RawMessage{}
	paths := []string{}
	err := file.decoded(document[file.peopleKey()], &people)
	err = file.decodedAfter(err, people[file.peopleDrivesKey()], &paths)
	file.keepPeople(document, people, edit(people, paths))
	return err
}

func (file SettingsFile) SaveBuckets(buckets []ConnectedBucket) error {
	return file.change(func(document map[string]json.RawMessage) error {
		document[file.bucketsKey()] = file.encoded(buckets)
		file.dropEmpty(document, file.bucketsKey(), len(buckets))
		return nil
	})
}

func (file SettingsFile) SavePeopleFrom(source PeopleSource) error {
	return file.change(func(document map[string]json.RawMessage) error {
		document[file.peopleFromKey()] = file.encoded(source)
		return nil
	})
}

func (file SettingsFile) RemovePeopleFrom() error {
	return file.change(func(document map[string]json.RawMessage) error {
		delete(document, file.peopleFromKey())
		return nil
	})
}

func (file SettingsFile) change(work func(map[string]json.RawMessage) error) error {
	err := changes.LocalLock{}.For(file.path).Hold(func() error {
		return file.changeLocked(work)
	})
	return file.saved(err)
}

func (file SettingsFile) changeLocked(work func(map[string]json.RawMessage) error) error {
	data, err := os.ReadFile(file.path)
	if err != nil {
		return err
	}
	document := map[string]json.RawMessage{}
	err = json.Unmarshal(data, &document)
	if err != nil {
		return err
	}
	err = work(document)
	if err != nil {
		return err
	}
	return accounts.NewPrivateFile(file.path).Write(document)
}

func (SettingsFile) saved(err error) error {
	if err != nil {
		return problem.Messages{}.SettingsNotSaved(err)
	}
	return nil
}

func (file SettingsFile) placeDrive(document map[string]json.RawMessage, drive SharedDrive) error {
	drives := []SharedDrive{}
	err := file.decoded(document[file.drivesKey()], &drives)
	index := slices.IndexFunc(drives, func(kept SharedDrive) bool {
		return kept.Path == drive.Path
	})
	document[file.drivesKey()] = file.encoded(file.placed(drives, index, drive))
	return err
}

func (SettingsFile) placed(drives []SharedDrive, index int, drive SharedDrive) []SharedDrive {
	if index < 0 {
		return append(drives, drive)
	}
	drives[index] = drive
	return drives
}

func (file SettingsFile) removeDrive(document map[string]json.RawMessage, path string) error {
	drives := []SharedDrive{}
	err := file.decoded(document[file.drivesKey()], &drives)
	document[file.drivesKey()] = file.encoded(slices.DeleteFunc(drives, func(kept SharedDrive) bool {
		return kept.Path == path
	}))
	closed := file.changePeople(document, func(_ map[string]json.RawMessage, paths []string) []string {
		return file.without(paths, func(kept string) bool { return kept == path })
	})
	return errors.Join(err, closed)
}

func (file SettingsFile) keepPeople(document map[string]json.RawMessage, people map[string]json.RawMessage, paths []string) {
	people[file.peopleDrivesKey()] = file.encoded(paths)
	file.dropEmpty(people, file.peopleDrivesKey(), len(paths))
	document[file.peopleKey()] = file.encoded(people)
	file.dropEmpty(document, file.peopleKey(), len(people)-file.plainLimits(people))
}

func (file SettingsFile) plainLimits(people map[string]json.RawMessage) int {
	limits := map[string]any{}
	err := json.Unmarshal(people[file.limitsKey()], &limits)
	if err != nil || slices.ContainsFunc(slices.Collect(maps.Values(limits)), file.isSet) {
		return 0
	}
	return 1
}

func (SettingsFile) isSet(value any) bool {
	return value != nil
}

func (SettingsFile) dropEmpty(document map[string]json.RawMessage, key string, count int) {
	if count == 0 {
		delete(document, key)
	}
}

func (SettingsFile) decoded(raw json.RawMessage, into any) error {
	if len(raw) == 0 {
		return nil
	}
	return json.Unmarshal(raw, into)
}

func (file SettingsFile) decodedAfter(earlier error, raw json.RawMessage, into any) error {
	if earlier != nil {
		return earlier
	}
	return file.decoded(raw, into)
}

func (SettingsFile) encoded(value any) json.RawMessage {
	data, _ := json.Marshal(value)
	return data
}
