type ClashMessage struct {
	Message string   `json:"message"`
	Clashes []string `json:"clashes,omitempty"`
}
