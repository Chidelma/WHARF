package s3

import (
	"slices"
	"time"
)

type Claim struct {
	Scope         Scope
	SignedHeaders []string
	Signature     string
	Time          string
	Payload       string
	Linked        bool
	Lasts         time.Duration
}

func (claim Claim) Lacks(names string) bool {
	return slices.Contains([]string{names, claim.Signature, claim.Time, claim.Payload}, "")
}
