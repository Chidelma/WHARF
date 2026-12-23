package s3

type UploadInfo struct {
	Key     string            `json:"key"`
	Meta    map[string]string `json:"meta"`
	Started int64             `json:"started"`
}
