package archives

type TreeEntry struct {
	Name            string
	Folder          bool
	SizeBytes       uint64
	ModifiedSeconds *int64
}
