package people

type PersonView struct {
	Id    string `json:"id"`
	Name  string `json:"name"`
	Admin bool   `json:"admin"`
}
