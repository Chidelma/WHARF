package settings_test

import (
	"encoding/json"
	"testing"

	"wharf/settings"
	"wharf/testkit"
)

func TestTheFileLimitIsReadFromTheSettings(t *testing.T) {
	setup := settings.PeopleSetup{}
	testkit.NewCheck(t).NoError(json.Unmarshal([]byte(`{"drives":["/a"],"limits":{"file_bytes":10}}`), &setup))
	testkit.NewCheck(t).True(setup.Limits.Allows(10) && !setup.Limits.Allows(11))
	testkit.NewCheck(t).True(settings.PeopleLimits{}.Allows(1 << 60))
}
