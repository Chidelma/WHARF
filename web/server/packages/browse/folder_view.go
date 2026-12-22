package browse

type FolderView struct {
	Path      string               `json:"path"`
	Items     []ItemView           `json:"items"`
	Truncated bool                 `json:"truncated"`
	ReadOnly  bool                 `json:"read_only"`
	Archive   bool                 `json:"archive"`
	Shares    map[string]ShareMark `json:"shares,omitempty"`
}
