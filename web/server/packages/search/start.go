package search

import "wharf/browse"

type Start struct {
	Folders []StartFolder
	Files   []browse.ItemView
	Private browse.PrivateFolders
}
