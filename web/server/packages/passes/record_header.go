package passes

type recordHeader struct {
	Format  string `json:"format"`
	Version uint32 `json:"version"`
}

func (recordHeader) current() recordHeader {
	return recordHeader{Format: "wharf-record", Version: 1}
}
