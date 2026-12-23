package s3

import (
	"crypto/sha256"
	"encoding/hex"
	"strings"
)

type ChunkSigner struct {
	key      SigningKey
	time     string
	scope    string
	previous string
}

func (ChunkSigner) method() string {
	return "AWS4-HMAC-SHA256-PAYLOAD"
}

func NewChunkSigner(key SigningKey, claim Claim) *ChunkSigner {
	return &ChunkSigner{key: key, time: claim.Time, scope: claim.Scope.Text(), previous: claim.Signature}
}

func (signer *ChunkSigner) Check(dataHash string, given string) error {
	empty := sha256.Sum256(nil)
	text := strings.Join([]string{signer.method(), signer.time, signer.scope, signer.previous, hex.EncodeToString(empty[:]), dataHash}, "\n")
	signer.previous = given
	return Verdict{}.Refuse(!signer.key.Signs(text, given), Faults{}.BadSignature())
}
