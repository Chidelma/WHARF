package remote

type listedObject struct {
	Key          string `xml:"Key"`
	Size         int64  `xml:"Size"`
	Tag          string `xml:"ETag"`
	LastModified string `xml:"LastModified"`
}
