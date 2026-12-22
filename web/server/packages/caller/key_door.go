package caller

type KeyDoor struct {
	key     string
	problem error
}

func OpenKeyDoor(folder string) KeyDoor {
	key, err := MachineKey{}.Open(folder)
	return KeyDoor{key: key, problem: err}
}

func (door KeyDoor) Of(given string) Who {
	return Who{Admin: door.opens(given)}
}

func (door KeyDoor) opens(given string) bool {
	return door.problem == nil && MachineKey{}.Matches(door.key, given)
}
