package preview

type LeadRow struct {
	First byte
	Last  byte
	Need  int
	Low   byte
	High  byte
}

func (row LeadRow) Holds(lead byte) bool {
	return lead >= row.First && lead <= row.Last
}
