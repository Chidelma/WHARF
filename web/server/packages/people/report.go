package people

import "wharf/settings"

type Report struct {
	Drives []DriveView           `json:"drives"`
	Limits settings.PeopleLimits `json:"limits"`
	People []PersonView          `json:"people"`
}
