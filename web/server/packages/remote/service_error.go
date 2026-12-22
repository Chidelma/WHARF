package remote

type serviceError struct {
	Code    string `xml:"Code"`
	Message string `xml:"Message"`
}
