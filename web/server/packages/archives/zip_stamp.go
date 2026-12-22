package archives

import (
	"archive/zip"
	"encoding/binary"
	"slices"
	"time"
)

type ZipStamp struct{}

func (ZipStamp) unixTimeTag() uint16 {
	return 0x5455
}

func (ZipStamp) windowsTimeTag() uint16 {
	return 0x000a
}

func (ZipStamp) fieldHead() int {
	return 4
}

func (ZipStamp) unixTimeLength() int {
	return 5
}

func (ZipStamp) windowsTimeLength() int {
	return 32
}

func (ZipStamp) windowsTicksPerSecond() uint64 {
	return 10_000_000
}

func (ZipStamp) windowsToUnixSeconds() int64 {
	return 11_644_473_600
}

func (ZipStamp) firstYear() int {
	return 1980
}

func (stamps ZipStamp) Seconds(file *zip.File) *int64 {
	candidates := append(stamps.fromFields(file.Extra), stamps.local(file.ModifiedDate, file.ModifiedTime))
	return stamps.first(candidates)
}

func (stamps ZipStamp) fromFields(extra []byte) []*int64 {
	candidates := []*int64{}
	for len(extra) >= stamps.fieldHead() {
		tag, data, rest := stamps.field(extra)
		candidates = append(candidates, stamps.unixTime(tag, data), stamps.windowsTime(tag, data))
		extra = rest
	}
	return candidates
}

func (stamps ZipStamp) field(extra []byte) (uint16, []byte, []byte) {
	tag := binary.LittleEndian.Uint16(extra)
	end := min(stamps.fieldHead()+int(binary.LittleEndian.Uint16(extra[2:])), len(extra))
	return tag, extra[stamps.fieldHead():end], extra[end:]
}

func (stamps ZipStamp) unixTime(tag uint16, data []byte) *int64 {
	if tag != stamps.unixTimeTag() || len(data) < stamps.unixTimeLength() || data[0]&1 == 0 {
		return nil
	}
	seconds := int64(binary.LittleEndian.Uint32(data[1:]))
	return &seconds
}

func (stamps ZipStamp) windowsTime(tag uint16, data []byte) *int64 {
	if tag != stamps.windowsTimeTag() || len(data) < stamps.windowsTimeLength() || binary.LittleEndian.Uint16(data[4:]) != 1 {
		return nil
	}
	seconds := int64(binary.LittleEndian.Uint64(data[8:])/stamps.windowsTicksPerSecond()) - stamps.windowsToUnixSeconds()
	return &seconds
}

func (stamps ZipStamp) local(date uint16, clock uint16) *int64 {
	parts := []int{int(date>>9) + stamps.firstYear(), int(date >> 5 & 0xf), int(date & 0x1f), int(clock >> 11), int(clock >> 5 & 0x3f), int(clock&0x1f) * 2}
	moment := time.Date(parts[0], time.Month(parts[1]), parts[2], parts[3], parts[4], parts[5], 0, time.Local)
	return stamps.matching(moment, parts)
}

func (ZipStamp) matching(moment time.Time, parts []int) *int64 {
	shown := []int{moment.Year(), int(moment.Month()), moment.Day(), moment.Hour(), moment.Minute(), moment.Second()}
	if !slices.Equal(shown, parts) {
		return nil
	}
	seconds := moment.Unix()
	return &seconds
}

func (stamps ZipStamp) first(candidates []*int64) *int64 {
	index := slices.IndexFunc(candidates, stamps.usable)
	if index < 0 {
		return nil
	}
	return candidates[index]
}

func (ZipStamp) usable(seconds *int64) bool {
	return seconds != nil && *seconds >= 0
}
