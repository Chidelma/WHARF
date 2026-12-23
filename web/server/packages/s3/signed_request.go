package s3

import (
	"crypto/sha256"
	"encoding/hex"
	"net/http"
	"slices"
	"strings"
	"time"
)

type SignedRequest struct {
	claim Claim
	text  string
}

func (SignedRequest) timeLayout() string {
	return "20060102T150405Z"
}

func (SignedRequest) mostSkew() time.Duration {
	return 15 * time.Minute
}

func ReadSignedRequest(request *http.Request) (SignedRequest, error) {
	claim, err := ClaimReader{}.Read(request)
	if err != nil {
		return SignedRequest{}, err
	}
	err = SignedRequest{}.checkHeaders(request.Header, claim.SignedHeaders)
	if err != nil {
		return SignedRequest{}, err
	}
	err = PayloadKind{}.Check(claim.Payload)
	if err != nil {
		return SignedRequest{}, err
	}
	digest := sha256.Sum256([]byte(CanonicalRequest{}.Text(request, claim)))
	text := strings.Join([]string{ClaimReader{}.method(), claim.Time, claim.Scope.Text(), hex.EncodeToString(digest[:])}, "\n")
	return SignedRequest{claim: claim, text: text}, nil
}

func (signed SignedRequest) AccessKey() string {
	return signed.claim.Scope.AccessKey
}

func (signed SignedRequest) Check(secret string, now time.Time) error {
	err := signed.checkSignature(secret)
	if err != nil {
		return err
	}
	return signed.checkTime(now.Truncate(time.Second))
}

func (signed SignedRequest) Proof(secret string) Proof {
	return Proof{BodyHash: PayloadKind{}.Hash(signed.claim.Payload), Chunks: signed.chunks(secret)}
}

func (signed SignedRequest) chunks(secret string) *ChunkSigner {
	if (PayloadKind{}).HasSignedChunks(signed.claim.Payload) {
		return NewChunkSigner(NewSigningKey(secret, signed.claim.Scope), signed.claim)
	}
	return nil
}

func (signed SignedRequest) checkSignature(secret string) error {
	if !NewSigningKey(secret, signed.claim.Scope).Signs(signed.text, signed.claim.Signature) {
		return Faults{}.BadSignature()
	}
	return nil
}

func (signed SignedRequest) checkTime(now time.Time) error {
	at, err := time.Parse(signed.timeLayout(), signed.claim.Time)
	switch {
	case err != nil || !strings.HasPrefix(signed.claim.Time, signed.claim.Scope.Date):
		return Faults{}.BadAuthorization()
	case signed.claim.Linked && !signed.isOpen(at, now):
		return Faults{}.LinkEnded()
	case !signed.claim.Linked && !signed.isFresh(at, now):
		return Faults{}.TimeSkewed()
	}
	return nil
}

func (signed SignedRequest) isOpen(at time.Time, now time.Time) bool {
	return at.Sub(now) <= signed.mostSkew() && now.Sub(at) <= signed.claim.Lasts
}

func (signed SignedRequest) isFresh(at time.Time, now time.Time) bool {
	return now.Sub(at).Abs() <= signed.mostSkew()
}

func (signed SignedRequest) checkHeaders(headers http.Header, names []string) error {
	needed := signed.needed(headers)
	unsigned := slices.ContainsFunc(needed, func(name string) bool {
		return !slices.Contains(names, name)
	})
	if unsigned {
		return Faults{}.UnsignedHeaders()
	}
	return nil
}

func (SignedRequest) needed(headers http.Header) []string {
	names := []string{}
	for name := range headers {
		names = append(names, strings.ToLower(name))
	}
	others := slices.DeleteFunc(names, func(name string) bool {
		return !strings.HasPrefix(name, "x-amz-")
	})
	return append(others, "host")
}
