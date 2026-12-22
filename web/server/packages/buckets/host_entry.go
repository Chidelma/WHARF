package buckets

type HostEntry struct {
	Host  string `json:"host"`
	Port  int    `json:"port"`
	Local bool   `json:"local,omitempty"`
}
