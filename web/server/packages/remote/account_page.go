package remote

type accountPage struct {
	Buckets []AccountBucket `xml:"Buckets>Bucket"`
	Next    string          `xml:"ContinuationToken"`
}
