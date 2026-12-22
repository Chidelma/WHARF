package apps

type KeyView struct {
	Name      string `json:"name"`
	AccessKey string `json:"access_key"`
	Prefix    string `json:"prefix,omitempty"`
	ReadOnly  bool   `json:"read_only"`
}
