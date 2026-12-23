package s3

type RoomUse struct {
	Used    uint64 `json:"used"`
	Counted int64  `json:"counted"`
}
