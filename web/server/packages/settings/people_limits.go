package settings

type PeopleLimits struct {
	FileBytes *uint64 `json:"file_bytes,omitempty"`
}

func (limits PeopleLimits) Allows(bytes uint64) bool {
	return limits.allows(limits.FileBytes, bytes)
}

func (PeopleLimits) allows(limit *uint64, bytes uint64) bool {
	return limit == nil || bytes <= *limit
}
