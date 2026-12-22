package preview

type TextView struct {
	Text      string `json:"text"`
	Truncated bool   `json:"truncated"`
	SizeBytes uint64 `json:"size_bytes"`
}
