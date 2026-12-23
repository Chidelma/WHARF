package s3

type CopyPlan struct {
	Source  string
	Meta    map[string]string
	Replace bool
}
