package network_test

import (
	"encoding/json"
	"net/netip"
	"testing"

	"wharf/network"
	"wharf/testkit"
)

func TestARangeHoldsItsAddresses(t *testing.T) {
	check := testkit.NewCheck(t)
	tailnet, err := network.ParseAddressRange("100.64.0.0/10")
	check.NoError(err)
	check.True(tailnet.Contains(netip.MustParseAddr("100.100.1.2")))
	check.True(!tailnet.Contains(netip.MustParseAddr("192.168.8.1")))
}

func TestOneAddressIsARangeOfOne(t *testing.T) {
	check := testkit.NewCheck(t)
	loopback, err := network.ParseAddressRange(" 127.0.0.1 ")
	check.NoError(err)
	check.True(loopback.Contains(netip.MustParseAddr("127.0.0.1")))
	check.True(!loopback.Contains(netip.MustParseAddr("127.0.0.2")))
}

func TestAMappedAddressCountsAsFourBytes(t *testing.T) {
	check := testkit.NewCheck(t)
	loopback, err := network.ParseAddressRange("127.0.0.1")
	check.NoError(err)
	check.True(loopback.Contains(netip.MustParseAddr("::ffff:127.0.0.1")))
}

func TestARangeIsMaskedToItsBase(t *testing.T) {
	check := testkit.NewCheck(t)
	home, err := network.ParseAddressRange("192.168.8.77/24")
	check.NoError(err)
	check.Equal("192.168.8.0/24", home.String())
}

func TestAHostNameIsRefused(t *testing.T) {
	_, err := network.ParseAddressRange("citadel.local")
	testkit.NewCheck(t).Equal(`"citadel.local" is not an address or a range of addresses, such as 100.64.0.0/10`, err.Error())
}

func TestABadRangeIsRefused(t *testing.T) {
	_, err := network.ParseAddressRange("10.0.0.0/99")
	testkit.NewCheck(t).True(err != nil)
}

func TestAListReadsFromJson(t *testing.T) {
	check := testkit.NewCheck(t)
	var list network.AddressList
	check.NoError(json.Unmarshal([]byte(`["127.0.0.1", "::1"]`), &list))
	check.True(list.Contains(netip.MustParseAddr("::1")))
	check.True(!list.Contains(netip.MustParseAddr("10.0.0.1")))
}

func TestABadListEntryStopsTheRead(t *testing.T) {
	var list network.AddressList
	testkit.NewCheck(t).True(json.Unmarshal([]byte(`["nowhere"]`), &list) != nil)
}

func TestANonTextEntryStopsTheRead(t *testing.T) {
	var list network.AddressList
	testkit.NewCheck(t).True(json.Unmarshal([]byte(`[7]`), &list) != nil)
}

func TestAnEmptyListHoldsNothing(t *testing.T) {
	testkit.NewCheck(t).True(!network.AddressList{}.Contains(netip.MustParseAddr("127.0.0.1")))
}

func TestAListOfAddressesIsParsedAndWrittenAsRanges(t *testing.T) {
	check := testkit.NewCheck(t)
	list, err := network.ParseAddressList([]string{"127.0.0.1", "100.64.0.0/10"})
	check.NoError(err)
	text, err := json.Marshal(list)
	check.NoError(err)
	check.Equal(`["127.0.0.1/32","100.64.0.0/10"]`, string(text))
	_, err = network.ParseAddressList([]string{"nowhere"})
	check.True(err != nil)
}
