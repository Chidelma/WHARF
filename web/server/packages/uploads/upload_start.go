package uploads

type UploadStart struct {
	Path   string
	Name   string
	Size   uint64
	Sha256 string
}
