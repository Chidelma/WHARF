package buckets

type BucketForm struct {
	Name     string `json:"name"`
	Endpoint string `json:"endpoint"`
	Region   string `json:"region,omitempty"`
	Bucket   string `json:"bucket"`
	Profile  string `json:"profile,omitempty"`
}
