package s3

import (
	"encoding/hex"
	"slices"
	"strings"
)

type PayloadKind struct{}

func (kind PayloadKind) known() []string {
	return append([]string{"UNSIGNED-PAYLOAD", "STREAMING-UNSIGNED-PAYLOAD-TRAILER"}, kind.signedChunks()...)
}

func (PayloadKind) signedChunks() []string {
	return []string{"STREAMING-AWS4-HMAC-SHA256-PAYLOAD", "STREAMING-AWS4-HMAC-SHA256-PAYLOAD-TRAILER"}
}

func (PayloadKind) hashLetters() int {
	return 64
}

func (kind PayloadKind) Check(text string) error {
	return kind.problemOf(kind.isKnown(text))
}

func (kind PayloadKind) Hash(text string) string {
	return kind.hashWhen(text, kind.looksHashed(text))
}

func (kind PayloadKind) HasSignedChunks(text string) bool {
	return slices.Contains(kind.signedChunks(), text)
}

func (PayloadKind) hashWhen(text string, hashed bool) string {
	if hashed {
		return strings.ToLower(text)
	}
	return ""
}

func (kind PayloadKind) looksHashed(text string) bool {
	_, err := hex.DecodeString(text)
	return err == nil && len(text) == kind.hashLetters()
}

func (kind PayloadKind) isKnown(text string) bool {
	found := []bool{slices.Contains(kind.known(), text), kind.looksHashed(text)}
	return slices.Contains(found, true)
}

func (PayloadKind) problemOf(known bool) error {
	if !known {
		return Faults{}.BadPayload()
	}
	return nil
}
