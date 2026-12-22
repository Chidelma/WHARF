package apps

type App struct {
	Name       string       `json:"name"`
	Drive      string       `json:"drive"`
	AccessKey  string       `json:"access_key"`
	SecretKey  string       `json:"secret_key"`
	FileBytes  *uint64      `json:"file_bytes,omitempty"`
	SpaceBytes *uint64      `json:"space_bytes,omitempty"`
	Allow      []string     `json:"allow"`
	Keys       []LimitedKey `json:"keys,omitempty"`
}
