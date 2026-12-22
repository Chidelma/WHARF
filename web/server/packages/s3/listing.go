package s3

type Listing struct {
	Entries   []Entry
	Truncated bool
}

func (listing Listing) LastKey() string {
	return listing.lastKeyOf(listing.Entries)
}

func (Listing) lastKeyOf(entries []Entry) string {
	if len(entries) == 0 {
		return ""
	}
	return entries[len(entries)-1].Key
}
