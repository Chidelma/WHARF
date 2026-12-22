package apps

type AppReport struct {
	Address string     `json:"address"`
	Port    int        `json:"port"`
	Drives  []AppDrive `json:"drives"`
	Apps    []AppView  `json:"apps"`
}
