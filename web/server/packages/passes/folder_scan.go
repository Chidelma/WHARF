package passes

type FolderScan struct {
	Files      map[string]LocalFile
	Skipped    []string
	Unreadable []string
}
