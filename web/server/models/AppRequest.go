type AppRequest struct {
	Name  string   `json:"name"`
	Drive string   `json:"drive"`
	Allow []string `json:"allow,omitempty"`
}
