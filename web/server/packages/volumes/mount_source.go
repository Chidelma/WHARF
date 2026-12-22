package volumes

type MountSource interface {
	NetworkMounts() []string
}
