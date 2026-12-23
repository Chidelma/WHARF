package computer

type Attempt struct {
	Misses int   `json:"misses"`
	Last   int64 `json:"last"`
}
