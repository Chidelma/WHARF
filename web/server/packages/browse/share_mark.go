package browse

type ShareMark struct {
	Owner    string `json:"owner"`
	Level    string `json:"level"`
	Everyone bool   `json:"everyone"`
}
