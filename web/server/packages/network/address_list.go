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

func ParseAddressList(texts []string) (AddressList, error) {
	return AddressList{}.parsed(texts)
}

func (list AddressList) parsed(texts []string) (AddressList, error) {
	for _, text := range texts {
		addressRange, err := ParseAddressRange(text)
		if err != nil {
			return nil, err
		}
		list = append(list, addressRange)
	}
	return list, nil
}
