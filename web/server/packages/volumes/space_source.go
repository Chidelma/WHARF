package volumes

type SpaceSource interface {
	SpaceOf(path string) *Space
}
