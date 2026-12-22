package problem

type MirrorMessages struct{}

func (MirrorMessages) UnknownMirror() error {
	return Messages{}.FolderMissing()
}

func (MirrorMessages) SettingsBroken(reason string) error {
	return &BadRequest{Message: "could not read or write the Wharf settings: " + reason}
}

func (MirrorMessages) DriveMissing(drive string) error {
	return &BadRequest{Message: "the drive " + drive + " is not connected"}
}

func (MirrorMessages) DriveInUse(drive string) error {
	return &BadRequest{Message: "the drive " + drive + " is already synced with a bucket"}
}

func (MirrorMessages) BucketInUse(bucket string) error {
	return &BadRequest{Message: "the bucket " + bucket + " is already synced with another drive"}
}

func (MirrorMessages) BucketNotEmpty(bucket string) error {
	return &BadRequest{Message: "the bucket " + bucket + " already holds files; choose an empty bucket, or the bucket this drive used before"}
}

func (MirrorMessages) BucketClaimed(bucket string) error {
	return &BadRequest{Message: "the bucket " + bucket + " belongs to another drive; Wharf will not change it"}
}

func (MirrorMessages) ReadOnlyDrive(drive string) error {
	return &BadRequest{Message: "Wharf cannot write to the drive " + drive + "; check that it is not read-only"}
}

func (MirrorMessages) MissingProfile(profile string) error {
	return &BadRequest{Message: "the AWS profile \"" + profile + "\" is not in the server's AWS credentials file; add it, then start the sync again"}
}
