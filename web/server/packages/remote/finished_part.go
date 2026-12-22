package remote

type finishedPart struct {
	Number int    `xml:"PartNumber"`
	Tag    string `xml:"ETag"`
}
