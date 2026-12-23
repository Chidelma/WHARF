package s3

type DeleteAnswer struct{}

func (answer DeleteAnswer) XML(results []DeleteResult, quiet bool) string {
	document := NewXMLDocument()
	document.Root("DeleteResult", func() {
		answer.writeAll(document, results, quiet)
	})
	return document.Finish()
}

func (answer DeleteAnswer) writeAll(document *XMLDocument, results []DeleteResult, quiet bool) {
	for _, result := range results {
		answer.write(document, result, quiet)
	}
}

func (answer DeleteAnswer) write(document *XMLDocument, result DeleteResult, quiet bool) {
	switch {
	case result.Failure != nil:
		answer.failed(document, result)
	case !quiet:
		answer.deleted(document, result.Key)
	}
}

func (DeleteAnswer) deleted(document *XMLDocument, key string) {
	document.Element("Deleted", func() {
		document.Text("Key", key)
	})
}

func (DeleteAnswer) failed(document *XMLDocument, result DeleteResult) {
	fault := Faults{}.Of(result.Failure)
	document.Element("Error", func() {
		document.Text("Key", result.Key)
		document.Text("Code", fault.Code)
		document.Text("Message", fault.Message)
	})
}
