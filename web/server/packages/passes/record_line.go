package passes

import "wharf/remote"

type recordLine struct {
	Path                string `json:"path"`
	LocalSize           uint64 `json:"local_size"`
	LocalModifiedMillis int64  `json:"local_modified_millis"`
	RemoteSize          uint64 `json:"remote_size"`
	Etag                string `json:"etag"`
}

func (recordLine) of(path string, file SyncedFile) recordLine {
	return recordLine{Path: path, LocalSize: file.Local.Size, LocalModifiedMillis: file.Local.ModifiedMillis, RemoteSize: file.Remote.Size, Etag: file.Remote.Tag}
}

func (line recordLine) file() SyncedFile {
	return SyncedFile{Local: LocalFile{Size: line.LocalSize, ModifiedMillis: line.LocalModifiedMillis}, Remote: remote.StoredObject{Size: line.RemoteSize, Tag: line.Etag}}
}
