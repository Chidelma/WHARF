package mirrors

type MirrorView struct {
	Id                string   `json:"id"`
	DriveId           string   `json:"drive_id"`
	DrivePath         string   `json:"drive_path"`
	DriveName         string   `json:"drive_name"`
	BucketId          string   `json:"bucket_id"`
	BucketName        string   `json:"bucket_name"`
	BucketText        string   `json:"bucket_text"`
	State             string   `json:"state"`
	Detail            string   `json:"detail"`
	Done              uint64   `json:"done"`
	Total             uint64   `json:"total"`
	Paused            bool     `json:"paused"`
	LastSyncedSeconds *int64   `json:"last_synced_seconds"`
	Uploaded          uint64   `json:"uploaded"`
	Deleted           uint64   `json:"deleted"`
	Matched           uint64   `json:"matched"`
	Failed            uint64   `json:"failed"`
	Problems          []string `json:"problems"`
	Clashes           []string `json:"clashes"`
}
