package s3

import "wharf/apps"

type Place struct {
	Bucket string
	Folder string
	Limit  apps.KeyLimit
}

func (place Place) CheckBucket(name string) error {
	return place.allowed(place.Bucket == name)
}

func (place Place) CheckKey(key string) error {
	return place.allowed(place.Limit.AllowsKey(key))
}

func (Place) allowed(ok bool) error {
	if !ok {
		return Faults{}.AccessDenied()
	}
	return nil
}
