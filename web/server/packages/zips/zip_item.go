package zips

import "wharf/browse"

type ZipItem struct {
	Path    string
	Name    string
	Private browse.PrivateFolders
}
