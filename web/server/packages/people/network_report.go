package people

import (
	"wharf/settings"
	"wharf/visits"
)

type NetworkReport struct {
	PeopleFrom *settings.PeopleSource `json:"people_from"`
	LastVisit  *visits.Visit          `json:"last_visit"`
}
