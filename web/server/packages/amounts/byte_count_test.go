package amounts_test

import (
	"testing"

	"wharf/amounts"
	"wharf/testkit"
)

func TestAByteCountIsZeroOrMore(t *testing.T) {
	check := testkit.NewCheck(t)
	found, err := amounts.ByteCount{}.Of(7)
	check.NoError(err)
	check.True(found == 7)
	_, negative := amounts.ByteCount{}.Of(-1)
	check.Equal("a size is a number of bytes, 0 or more", negative.Error())
}

func TestAnOptionalByteCount(t *testing.T) {
	check := testkit.NewCheck(t)
	none, err := amounts.ByteCount{}.Optional(nil)
	check.NoError(err)
	check.True(none == nil)
	seven, minus := int64(7), int64(-1)
	found, err := amounts.ByteCount{}.Optional(&seven)
	check.NoError(err)
	check.True(*found == 7)
	_, negative := amounts.ByteCount{}.Optional(&minus)
	check.True(negative != nil)
}
