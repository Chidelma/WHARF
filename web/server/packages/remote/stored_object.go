package remote

import "strings"

type StoredObject struct {
	Size uint64
	Tag  string
}

func (StoredObject) Of(size int64, tag string) StoredObject {
	return StoredObject{Size: uint64(max(size, 0)), Tag: StoredObject{}.quoted(strings.Trim(strings.TrimSpace(tag), `"`))}
}

func (StoredObject) quoted(bare string) string {
	if bare == "" {
		return ""
	}
	return `"` + bare + `"`
}
