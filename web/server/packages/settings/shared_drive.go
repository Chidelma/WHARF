package settings

type SharedDrive struct {
	Path   string `json:"path"`
	Access string `json:"access"`
}

func (SharedDrive) readWrite() string {
	return "read-write"
}

func (drive SharedDrive) Writable() bool {
	return drive.Access == drive.readWrite()
}
