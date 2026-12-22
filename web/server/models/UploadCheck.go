type UploadCheck struct {
	Path   string `json:"path"`
	Name   string `json:"name"`
	Size   uint64 `json:"size"`
	Sha256 string `json:"sha256"`
}
