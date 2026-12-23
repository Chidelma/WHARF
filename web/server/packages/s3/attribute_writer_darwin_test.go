package s3

import (
	"testing"

	"wharf/testkit"
)

func TestAPathWithAZeroByteCannotBeSet(t *testing.T) {
	testkit.NewCheck(t).True(AttributeWriter{}.set("a\x00b", []byte("x")) != nil)
}
