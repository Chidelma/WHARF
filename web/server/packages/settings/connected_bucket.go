package settings

type ConnectedBucket struct {
	Id        string `json:"id"`
	Name      string `json:"name"`
	Endpoint  string `json:"endpoint"`
	Region    string `json:"region"`
	Bucket    string `json:"bucket"`
	Profile   string `json:"profile"`
	PathStyle bool   `json:"path_style"`
}
