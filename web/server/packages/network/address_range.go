package network

import (
	"encoding/json"
	"fmt"
	"net/netip"
	"strings"
)

type AddressRange struct {
	prefix netip.Prefix
}

func (AddressRange) rangeMark() string {
	return "/"
}

func (AddressRange) problemFormat() string {
	return "%q is not an address or a range of addresses, such as 100.64.0.0/10"
}

func ParseAddressRange(text string) (AddressRange, error) {
	prefix, err := AddressRange{}.prefixOf(strings.TrimSpace(text))
	if err != nil {
		return AddressRange{}, fmt.Errorf(AddressRange{}.problemFormat(), text)
	}
	return AddressRange{prefix: prefix.Masked()}, nil
}

func (addressRange AddressRange) prefixOf(text string) (netip.Prefix, error) {
	if strings.Contains(text, addressRange.rangeMark()) {
		return netip.ParsePrefix(text)
	}
	return addressRange.singleAddress(text)
}

func (AddressRange) singleAddress(text string) (netip.Prefix, error) {
	address, err := netip.ParseAddr(text)
	if err != nil {
		return netip.Prefix{}, err
	}
	return netip.PrefixFrom(address, address.BitLen()), nil
}

func (addressRange AddressRange) Contains(address netip.Addr) bool {
	return addressRange.prefix.Contains(address.Unmap())
}

func (addressRange AddressRange) String() string {
	return addressRange.prefix.String()
}

func (addressRange AddressRange) MarshalJSON() ([]byte, error) {
	return json.Marshal(addressRange.String())
}

func (addressRange *AddressRange) UnmarshalJSON(data []byte) error {
	var text string
	if err := json.Unmarshal(data, &text); err != nil {
		return err
	}
	parsed, err := ParseAddressRange(text)
	if err != nil {
		return err
	}
	*addressRange = parsed
	return nil
}
