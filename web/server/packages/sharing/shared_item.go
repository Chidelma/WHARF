package sharing

import "wharf/browse"

type SharedItem struct {
	Path  string
	Item  browse.ItemView
	Owner string
	Share Share
}
