package apps

import (
	"net/netip"
	"strconv"
	"strings"

	"wharf/problem"
)

type AddressText struct{}

func (AddressText) mark() string {
	return "/"
}

func (texts AddressText) Normalize(given []string) ([]string, error) {
	found := []string{}
	for _, text := range given {
		normal, err := texts.one(text)
		if err != nil {
			return nil, err
		}
		found = append(found, normal)
	}
	return found, nil
}

func (texts AddressText) one(text string) (string, error) {
	address, bits, marked := strings.Cut(strings.TrimSpace(text), texts.mark())
	base, err := netip.ParseAddr(address)
	if err != nil {
		return "", problem.Messages{}.BadAddress(text)
	}
	width, err := texts.width(bits, marked, base.BitLen())
	if err != nil {
		return "", problem.Messages{}.BadAddress(text)
	}
	return netip.PrefixFrom(base, width).String(), nil
}

func (texts AddressText) width(bits string, marked bool, most int) (int, error) {
	if !marked {
		return most, nil
	}
	return texts.within(bits, most)
}

func (AddressText) within(bits string, most int) (int, error) {
	width, err := strconv.ParseUint(strings.TrimSpace(bits), 10, 8)
	if err != nil || int(width) > most {
		return 0, strconv.ErrRange
	}
	return int(width), nil
}
