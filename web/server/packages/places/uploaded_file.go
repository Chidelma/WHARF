package places

import "wharf/uploads"

type UploadedFile struct {
	File  string
	Clash uploads.ClashRule
}
