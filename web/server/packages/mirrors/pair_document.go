package mirrors

type pairDocument struct {
	Version uint32 `json:"version"`
	Pairs   []Pair `json:"pairs"`
}
