package s3

import "wharf/apps"

type Place struct {
	Bucket     string
	Folder     string
	Limit      apps.KeyLimit
	Writable   bool
	FileBytes  *uint64
	SpaceBytes *uint64
	Settings   string
}

func (place Place) CheckBucket(name string) error {
	return place.allowed(place.Bucket == name)
}

func (place Place) CheckKey(key string) error {
	return place.allowed(place.Limit.AllowsKey(key))
}

func (place Place) CheckWrites() error {
	return place.allowed(place.writes())
}

func (place Place) writes() bool {
	return place.Writable && !place.Limit.ReadOnly
}

func (Place) allowed(ok bool) error {
	if !ok {
		return Faults{}.AccessDenied()
	}
	return nil
}
