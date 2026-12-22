package settings

type PeopleSetup struct {
	Drives []string     `json:"drives"`
	Limits PeopleLimits `json:"limits"`
}
