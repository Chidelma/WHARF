package s3

import (
	"encoding/hex"
	"slices"
)

type PayloadKind struct{}

func (PayloadKind) known() []string {
	return []string{
		"UNSIGNED-PAYLOAD", "STREAMING-UNSIGNED-PAYLOAD-TRAILER",
		"STREAMING-AWS4-HMAC-SHA256-PAYLOAD", "STREAMING-AWS4-HMAC-SHA256-PAYLOAD-TRAILER",
	}
}

func (PayloadKind) hashLetters() int {
	return 64
}

func (kind PayloadKind) Check(text string) error {
	return kind.problemOf(kind.isKnown(text))
}

func (kind PayloadKind) isKnown(text string) bool {
	_, err := hex.DecodeString(text)
	return slices.Contains(kind.known(), text) || (err == nil && len(text) == kind.hashLetters())
}

func (PayloadKind) problemOf(known bool) error {
	if !known {
		return Faults{}.BadPayload()
	}
	return nil
}
