package remote

type ObjectEntry struct {
	Name     string
	Folder   bool
	Size     uint64
	Modified *int64
}
