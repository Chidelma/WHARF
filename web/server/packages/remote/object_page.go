package remote

type objectPage struct {
	Folders []string       `xml:"CommonPrefixes>Prefix"`
	Objects []listedObject `xml:"Contents"`
	Next    string         `xml:"NextContinuationToken"`
}
