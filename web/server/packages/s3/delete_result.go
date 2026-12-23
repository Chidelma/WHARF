package s3

type DeleteResult struct {
	Key     string
	Failure error
}
