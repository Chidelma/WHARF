package passes

type PassReport struct {
	Uploaded uint64
	Restored uint64
	Trashed  uint64
	Purged   uint64
	Matched  uint64
	Clashes  []string
	Skipped  []string
	Failed   []string
}

func (report *PassReport) add(result stepResult) {
	switch result.kind {
	case result.uploaded():
		report.Uploaded++
	case result.restored():
		report.Restored++
	case result.trashed():
		report.Trashed++
	case result.matched():
		report.Matched++
	case result.skipped():
		report.Skipped = append(report.Skipped, result.path+": "+result.problem)
	case result.failed():
		report.Failed = append(report.Failed, result.path+": "+result.problem)
	}
}

func (report *PassReport) addPurge(path string, err error) {
	if err != nil {
		report.Failed = append(report.Failed, path+": "+err.Error())
		return
	}
	report.Purged++
}
