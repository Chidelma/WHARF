package apps

import (
	"net/netip"

	"wharf/network"
)

type App struct {
	Name       string       `json:"name"`
	Drive      string       `json:"drive"`
	AccessKey  string       `json:"access_key"`
	SecretKey  string       `json:"secret_key"`
	FileBytes  *uint64      `json:"file_bytes,omitempty"`
	SpaceBytes *uint64      `json:"space_bytes,omitempty"`
	Allow      []string     `json:"allow"`
	Keys       []LimitedKey `json:"keys,omitempty"`
}

func (app App) Admits(address netip.Addr) bool {
	ranges, _ := network.ParseAddressList(app.Allow)
	return ranges.Contains(address)
}

func (app App) Passes() []Pass {
	whole := Pass{App: app, AccessKey: app.AccessKey, SecretKey: app.SecretKey}
	return append([]Pass{whole}, app.limitedPasses()...)
}

func (app App) limitedPasses() []Pass {
	passes := []Pass{}
	for _, key := range app.Keys {
		passes = append(passes, Pass{App: app, AccessKey: key.AccessKey, SecretKey: key.SecretKey, Limit: key.KeyLimit})
	}
	return passes
}
