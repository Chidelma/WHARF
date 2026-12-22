package passes

type stepResult struct {
	path    string
	kind    string
	problem string
	file    SyncedFile
}

func (stepResult) uploaded() string {
	return "uploaded"
}

func (stepResult) restored() string {
	return "restored"
}

func (stepResult) trashed() string {
	return "trashed"
}

func (stepResult) matched() string {
	return "matched"
}

func (stepResult) forgot() string {
	return "forgot"
}

func (stepResult) skipped() string {
	return "skipped"
}

func (stepResult) failed() string {
	return "failed"
}

func (result stepResult) apply(record map[string]SyncedFile) {
	switch result.kind {
	case result.uploaded(), result.restored(), result.matched():
		record[result.path] = result.file
	case result.trashed(), result.forgot():
		delete(record, result.path)
	}
}
