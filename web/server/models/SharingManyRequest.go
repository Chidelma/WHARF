type SharingManyRequest struct {
	Paths    []string          `json:"paths"`
	Everyone *string           `json:"everyone"`
	People   map[string]string `json:"people,omitempty"`
}
