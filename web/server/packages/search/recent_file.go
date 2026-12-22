package search

import "wharf/browse"

type RecentFile struct {
	Drive  string          `json:"drive"`
	Place  string          `json:"place"`
	Folder string          `json:"folder"`
	Item   browse.ItemView `json:"item"`
}
