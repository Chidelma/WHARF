type SessionView struct {
	Name      string `json:"name"`
	Admin     bool   `json:"admin"`
	Machine   bool   `json:"machine"`
	CanSignIn bool   `json:"can_sign_in"`
	Problem   string `json:"problem"`
}
