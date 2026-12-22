type KeyRequest struct {
	Name     string `json:"name"`
	Prefix   string `json:"prefix,omitempty"`
	ReadOnly bool   `json:"read_only,omitempty"`
}
