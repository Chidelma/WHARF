package s3

import (
	"log"
	"net/http"
)

type Fault struct {
	Code    string
	Status  int
	Message string
}

func (Fault) root() string {
	return "Error"
}

func (fault Fault) Error() string {
	return fault.Code + ": " + fault.Message
}

func (fault Fault) Response() *http.Response {
	fault.report()
	return Replies{}.XML(fault.Status, fault.body())
}

func (fault Fault) body() string {
	document := NewXMLDocument()
	document.Element(fault.root(), func() {
		document.Text("Code", fault.Code)
		document.Text("Message", fault.Message)
	})
	return document.Finish()
}

func (fault Fault) report() {
	if fault.Status >= http.StatusInternalServerError {
		log.Printf("S3 request failed: %s", fault.Message)
	}
}
