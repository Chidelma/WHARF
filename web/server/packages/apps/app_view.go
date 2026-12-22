package apps

type AppView struct {
	Name       string    `json:"name"`
	Drive      string    `json:"drive"`
	DriveName  string    `json:"drive_name"`
	Connected  bool      `json:"connected"`
	Writable   bool      `json:"writable"`
	AccessKey  string    `json:"access_key"`
	Allow      []string  `json:"allow"`
	Refused    *Refusal  `json:"refused,omitempty"`
	FileBytes  *uint64   `json:"file_bytes,omitempty"`
	SpaceBytes *uint64   `json:"space_bytes,omitempty"`
	Keys       []KeyView `json:"keys,omitempty"`
}
