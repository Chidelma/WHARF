type SharingRequest struct {
	Path     string            `json:"path"`
	Everyone *string           `json:"everyone"`
	People   map[string]string `json:"people,omitempty"`
}
