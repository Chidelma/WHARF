package s3

import (
	"path/filepath"

	"wharf/problem"
	"wharf/uploads"
)

type Room struct {
	book       RoomBook
	fileBytes  *uint64
	spaceBytes *uint64
}

func NewRoom(place Place) Room {
	state := filepath.Join(place.Settings, "rooms", place.Bucket)
	return Room{book: NewRoomBook(place.Folder, state), fileBytes: place.FileBytes, spaceBytes: place.SpaceBytes}
}

func (room Room) CheckLength(details PutDetails) error {
	return Verdict{}.Refuse(room.needsLength(details), Faults{}.MissingContentLength())
}

func (room Room) CheckFile(bytes int64) error {
	return room.refuseLarge(uint64(bytes))
}

func (room Room) needsLength(details PutDetails) bool {
	return (room.fileBytes != nil || room.spaceBytes != nil) && !details.Known
}

func (room Room) refuseLarge(bytes uint64) error {
	if room.fileBytes != nil && bytes > *room.fileBytes {
		return room.tooLarge(bytes, *room.fileBytes)
	}
	return nil
}

func (room Room) Hold(bytes int64) (Hold, error) {
	err := room.CheckFile(bytes)
	if err != nil {
		return Hold{}, err
	}
	return room.reserve(uint64(bytes))
}

func (room Room) reserve(bytes uint64) (Hold, error) {
	if room.spaceBytes == nil {
		return Hold{}, nil
	}
	return room.book.Reserve(bytes, *room.spaceBytes)
}

func (Room) tooLarge(bytes uint64, limit uint64) error {
	refused := problem.Messages{}.FileTooLarge(uploads.SizeText{}.Of(bytes), uploads.SizeText{}.Of(limit))
	return Faults{}.TooLarge(refused.Error())
}
