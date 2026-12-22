package buckets_test

import (
	"testing"

	"wharf/buckets"
	"wharf/testkit"
)

func TestTheUsualPortsAreNamed(t *testing.T) {
	testkit.NewCheck(t).Equal("80, 443, 8080, 9000 or 15811", buckets.Endpoint{}.PortsText(buckets.Endpoint{}.Ports()))
}

func TestABrokenAddressIsNotAWebAddress(t *testing.T) {
	testkit.NewCheck(t).True(!buckets.Endpoint{}.IsWeb())
	testkit.NewCheck(t).True(buckets.NewEndpoint("https://s3.example.com").IsWeb())
	testkit.NewCheck(t).True(!buckets.NewEndpoint("https://bad\x7fhost").IsWeb())
	testkit.NewCheck(t).True(!buckets.NewEndpoint("https://").IsWeb())
}

func TestLocalhostNamesAreKnown(t *testing.T) {
	testkit.NewCheck(t).True(buckets.NewEndpoint("http://localhost:9000").IsLocalhostName())
	testkit.NewCheck(t).True(buckets.NewEndpoint("http://s3.localhost").IsLocalhostName())
	testkit.NewCheck(t).True(!buckets.NewEndpoint("http://127.0.0.1").IsLocalhostName())
}
