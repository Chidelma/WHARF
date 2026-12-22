package network

import (
	"net/netip"
	"slices"
)

type AddressList []AddressRange

func (list AddressList) Contains(address netip.Addr) bool {
	return slices.ContainsFunc(list, func(addressRange AddressRange) bool {
		return addressRange.Contains(address)
	})
}
