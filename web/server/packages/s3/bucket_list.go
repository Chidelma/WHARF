package s3

import (
	"os"
	"time"
)

type BucketList struct {
	place Place
}

func (BucketList) owner() string {
	return "wharf"
}

func NewBucketList(place Place) BucketList {
	return BucketList{place: place}
}

func (list BucketList) XML() string {
	changed := list.changed()
	document := NewXMLDocument()
	document.Root("ListAllMyBucketsResult", func() {
		document.Element("Owner", func() {
			document.Text("ID", list.owner())
			document.Text("DisplayName", list.owner())
		})
		document.Element("Buckets", func() {
			document.Element("Bucket", func() {
				document.Text("Name", list.place.Bucket)
				document.Text("CreationDate", IsoTime{}.Of(changed))
			})
		})
	})
	return document.Finish()
}

func (list BucketList) changed() time.Time {
	info, err := os.Stat(list.place.Folder)
	if err != nil {
		return time.Unix(0, 0)
	}
	return info.ModTime()
}
