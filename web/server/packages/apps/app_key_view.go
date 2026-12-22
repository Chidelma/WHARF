package apps

type AppKeyView struct {
	Name      string `json:"name"`
	AccessKey string `json:"access_key"`
	SecretKey string `json:"secret_key"`
	KeyName   string `json:"key_name,omitempty"`
	Prefix    string `json:"prefix,omitempty"`
	ReadOnly  bool   `json:"read_only,omitempty"`
}
