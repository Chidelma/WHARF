package mirrors

type MirrorSummary struct {
	Uploaded uint64 `json:"uploaded"`
	Deleted  uint64 `json:"deleted"`
	Matched  uint64 `json:"matched"`
	Failed   uint64 `json:"failed"`
}
