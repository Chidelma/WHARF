package mirrors

import (
	"slices"
	"strings"

	"wharf/drives"
	"wharf/passes"
	"wharf/settings"
)

type Pair struct {
	Id           string   `json:"id"`
	Name         string   `json:"name"`
	Drive        string   `json:"drive"`
	DriveId      string   `json:"drive_id"`
	VolumeId     *string  `json:"volume_id"`
	Endpoint     string   `json:"endpoint"`
	Region       string   `json:"region"`
	Bucket       string   `json:"bucket"`
	PathStyle    bool     `json:"path_style"`
	Profile      string   `json:"profile"`
	Paused       bool     `json:"paused"`
	CheckMinutes uint32   `json:"check_minutes"`
	ExtraIgnored []string `json:"extra_ignored"`
}

func (Pair) usualMinutes() uint32 {
	return 5
}

func (pair Pair) Of(name string, drive string, bucket settings.ConnectedBucket) Pair {
	return Pair{
		Name: name, Drive: drive, Endpoint: bucket.Endpoint, Region: bucket.Region, Bucket: bucket.Bucket,
		PathStyle: true, Profile: bucket.Profile, CheckMinutes: pair.usualMinutes(), ExtraIgnored: []string{},
	}
}

func (pair Pair) RemoteText() string {
	return pair.Bucket + " at " + pair.Endpoint
}

func (pair Pair) SameBucket(other Pair) bool {
	return drives.MirrorPair{Endpoint: pair.Endpoint, Bucket: pair.Bucket}.SameBucket(other.Endpoint, other.Bucket)
}

func (pair Pair) SameMirror(other Pair) bool {
	return pair.DriveId == other.DriveId && pair.Endpoint == other.Endpoint && pair.Bucket == other.Bucket
}

func (pair Pair) Rules() passes.IgnoreRules {
	names := []string{DriveMarker{}.FileName(), RestoreMark{}.FileName(), ".wharf-trash", ".wharf"}
	return passes.UsualRules().With(slices.Concat(names, pair.ExtraIgnored), []string{".wharf-upload"})
}

func (pair Pair) Connected() settings.ConnectedBucket {
	return settings.ConnectedBucket{Endpoint: pair.Endpoint, Region: pair.Region, Bucket: pair.Bucket, Profile: pair.Profile, PathStyle: pair.PathStyle}
}

func (pair Pair) Overlaps(folder string) bool {
	return pair.holds(pair.Drive, folder) || pair.holds(folder, pair.Drive)
}

func (Pair) holds(outer string, inner string) bool {
	return strings.HasPrefix(strings.TrimRight(inner, "/")+"/", strings.TrimRight(outer, "/")+"/")
}
