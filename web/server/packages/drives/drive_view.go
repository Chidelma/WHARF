package drives

type DriveView struct {
	Id         string  `json:"id"`
	Name       string  `json:"name"`
	Path       string  `json:"path"`
	Drive      string  `json:"drive"`
	DriveName  string  `json:"drive_name"`
	Open       bool    `json:"open,omitempty"`
	TotalBytes *uint64 `json:"total_bytes"`
	FreeBytes  *uint64 `json:"free_bytes"`
	Shared     bool    `json:"shared"`
	Writable   bool    `json:"writable"`
	Vault      bool    `json:"vault,omitempty"`
	Place      string  `json:"place,omitempty"`
	Machine    bool    `json:"machine,omitempty"`
}
