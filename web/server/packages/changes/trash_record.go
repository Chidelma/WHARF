package changes

type TrashRecord struct {
	Id             string `json:"id"`
	Path           string `json:"path"`
	Folder         bool   `json:"folder"`
	SizeBytes      uint64 `json:"size_bytes"`
	DeletedSeconds uint64 `json:"deleted_seconds"`
}
