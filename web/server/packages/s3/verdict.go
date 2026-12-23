package s3

type Verdict struct{}

func (verdict Verdict) Refuse(bad bool, fault Fault) error {
	return verdict.refused(bad, fault)
}

func (Verdict) refused(bad bool, fault Fault) error {
	if bad {
		return fault
	}
	return nil
}
