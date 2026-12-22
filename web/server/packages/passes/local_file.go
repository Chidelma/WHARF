package passes

import "io/fs"

type LocalFile struct {
	Size           uint64
	ModifiedMillis int64
}

func (LocalFile) Of(about fs.FileInfo) LocalFile {
	return LocalFile{Size: uint64(max(about.Size(), 0)), ModifiedMillis: about.ModTime().UnixMilli()}
}
