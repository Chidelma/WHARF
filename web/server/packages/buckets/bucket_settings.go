package buckets

type BucketSettings struct {
	Local           bool             `json:"local"`
	Profiles        []string         `json:"profiles"`
	CredentialsFile string           `json:"credentials_file"`
	Problems        []ProfileProblem `json:"problems"`
}
