package buckets

type BucketView struct {
	Id        string `json:"id"`
	Name      string `json:"name"`
	Bucket    string `json:"bucket"`
	Endpoint  string `json:"endpoint"`
	Profile   string `json:"profile"`
	Automatic bool   `json:"automatic"`
}
