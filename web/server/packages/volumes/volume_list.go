package volumes

import "time"

type VolumeList struct {
	mounts MountSource
	space  SpaceSource
	wait   time.Duration
}

func NewVolumeList(mounts MountSource, space SpaceSource, wait time.Duration) VolumeList {
	return VolumeList{mounts: mounts, space: space, wait: wait}
}

func SystemVolumes() VolumeList {
	return NewVolumeList(SystemMounts{}, SystemSpace{}, 2*time.Second)
}

func (list VolumeList) MountPaths() []string {
	return list.mounts.NetworkMounts()
}

func (list VolumeList) Read() []Volume {
	paths := list.mounts.NetworkMounts()
	spaces := list.spaces(paths)
	found := make([]Volume, 0, len(paths))
	for index, path := range paths {
		found = append(found, VolumeAt(path, spaces[index]))
	}
	return found
}

func (list VolumeList) spaces(paths []string) []*Space {
	answers := make(chan spaceAnswer, len(paths))
	for index, path := range paths {
		go list.ask(index, path, answers)
	}
	return list.collect(answers, len(paths), time.After(list.wait))
}

func (list VolumeList) ask(index int, path string, answers chan<- spaceAnswer) {
	answers <- spaceAnswer{index: index, space: list.space.SpaceOf(path)}
}

func (VolumeList) collect(answers <-chan spaceAnswer, count int, deadline <-chan time.Time) []*Space {
	spaces := make([]*Space, count)
	for waiting := count; waiting > 0; waiting-- {
		select {
		case answer := <-answers:
			spaces[answer.index] = answer.space
		case <-deadline:
			return spaces
		}
	}
	return spaces
}
