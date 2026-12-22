package release

import "os"

type Release struct{}

func (Release) healthy() string {
	return "ok"
}

func (Release) knownVersion() string {
	return "0.1.0"
}

func (Release) versionName() string {
	return "WHARF_VERSION"
}

func (release Release) Status() string {
	return release.healthy()
}

func (release Release) Version() string {
	if version := os.Getenv(release.versionName()); version != "" {
		return version
	}
	return release.knownVersion()
}
