package s3

type CompletePart struct {
	Number int    `xml:"PartNumber"`
	ETag   string `xml:"ETag"`
}
