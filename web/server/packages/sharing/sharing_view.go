package sharing

type SharingView struct {
	Everyone *string           `json:"everyone"`
	People   map[string]string `json:"people"`
	Names    []string          `json:"names"`
	Mixed    bool              `json:"mixed"`
}
