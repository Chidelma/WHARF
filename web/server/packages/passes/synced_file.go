package passes

import "wharf/remote"

type SyncedFile struct {
	Local  LocalFile
	Remote remote.StoredObject
}
