type UploadCheck struct {
	Path   string `json:"path"`
	Name   string `json:"name"`
	Size   int64 `json:"size"`
	Sha256 string `json:"sha256"`
}
