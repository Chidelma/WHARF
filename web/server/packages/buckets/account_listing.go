package buckets

import "wharf/settings"

type AccountListing struct {
	Buckets  []settings.ConnectedBucket `json:"buckets"`
	Problems []ProfileProblem           `json:"problems"`
}
