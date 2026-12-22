package settings

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"

	"wharf/network"
)

type ServerSettings struct {
	AdminFrom    network.AddressList `json:"admin_from"`
	PeopleFrom   *PeopleSource       `json:"people_from"`
	SharedDrives []SharedDrive       `json:"shared_drives"`
	Buckets      []ConnectedBucket   `json:"connected_buckets"`
	People       PeopleSetup         `json:"people"`
	S3Listen     string              `json:"s3_listen"`
	Folder       string              `json:"-"`
	File         string              `json:"-"`
}

func (ServerSettings) settingsName() string {
	return "WHARF_CONFIG"
}

func (ServerSettings) noSettings() error {
	return errors.New("WHARF_CONFIG does not name the settings file (server.json)")
}

func FromEnvironment() (ServerSettings, error) {
	path := os.Getenv(ServerSettings{}.settingsName())
	if path == "" {
		return ServerSettings{}, ServerSettings{}.noSettings()
	}
	return Load(path)
}

func Load(path string) (ServerSettings, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return ServerSettings{}, fmt.Errorf("cannot read the settings file %s: %w", path, err)
	}
	return ServerSettings{}.parse(path, data)
}

func (ServerSettings) parse(path string, data []byte) (ServerSettings, error) {
	var found ServerSettings
	if err := json.Unmarshal(data, &found); err != nil {
		return ServerSettings{}, fmt.Errorf("the settings file %s is not valid: %w", path, err)
	}
	found.Folder = filepath.Dir(path)
	found.File = path
	return found, found.check()
}

func (found ServerSettings) check() error {
	if found.PeopleFrom == nil {
		return nil
	}
	return found.PeopleFrom.Check()
}
