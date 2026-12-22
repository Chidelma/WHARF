package people

type DriveView struct {
	Id        string `json:"id"`
	Name      string `json:"name"`
	Path      string `json:"path"`
	Open      bool   `json:"open"`
	Connected bool   `json:"connected"`
	Writable  bool   `json:"writable"`
	Group     string `json:"group"`
}
