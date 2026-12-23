package s3

import (
	"log"
	"os"
)

type Hold struct {
	book  RoomBook
	bytes uint64
	file  *os.File
}

func (hold Hold) Release(kept bool) {
	hold.report(hold.give(kept))
}

func (hold Hold) give(kept bool) error {
	if hold.file == nil {
		return nil
	}
	return hold.book.Give(hold, kept)
}

func (Hold) report(err error) {
	if err != nil {
		log.Printf("wharf: cannot give back the space held for an app: %v", err)
	}
}
