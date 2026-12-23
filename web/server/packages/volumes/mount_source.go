package volumes

type MountSource interface {
	Mounts() []string
}
