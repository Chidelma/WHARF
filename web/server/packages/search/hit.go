package search

import "wharf/browse"

type Hit struct {
	Query     string           `json:"query"`
	Folder    string           `json:"folder"`
	Item      *browse.ItemView `json:"item"`
	Scanned   uint64           `json:"scanned"`
	Done      bool             `json:"done"`
	Truncated bool             `json:"truncated"`
}
