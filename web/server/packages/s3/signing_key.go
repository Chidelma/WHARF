package s3

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
)

type SigningKey struct {
	key []byte
}

func (SigningKey) start() string {
	return "AWS4"
}

func NewSigningKey(secret string, scope Scope) SigningKey {
	return SigningKey{key: []byte(SigningKey{}.start() + secret)}.through(scope.Steps())
}

func (key SigningKey) Sign(text string) []byte {
	mac := hmac.New(sha256.New, key.key)
	mac.Write([]byte(text))
	return mac.Sum(nil)
}

func (key SigningKey) Signs(text string, signature string) bool {
	given, _ := hex.DecodeString(signature)
	return hmac.Equal(key.Sign(text), given)
}

func (key SigningKey) through(steps []string) SigningKey {
	for _, step := range steps {
		key = SigningKey{key: key.Sign(step)}
	}
	return key
}
