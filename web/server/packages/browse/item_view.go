package browse

type ItemView struct {
	Name            string `json:"name"`
	Kind            string `json:"kind"`
	SizeBytes       uint64 `json:"size_bytes"`
	ModifiedSeconds *int64 `json:"modified_seconds"`
	Hidden          bool   `json:"hidden"`
	Opens           bool   `json:"opens"`
}
