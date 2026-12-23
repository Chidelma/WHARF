package places

import (
	"slices"
	"strings"

	"wharf/accounts"
	"wharf/browse"
	"wharf/containers"
	"wharf/problem"
)

type ComputerPlaces struct {
	places Places
}

func (places Places) Computer() ComputerPlaces {
	return ComputerPlaces{places: places}
}

func (computer ComputerPlaces) Owns(id string) bool {
	return strings.HasPrefix(id, computer.places.computer.Prefix())
}

func (computer ComputerPlaces) Spot(visitor Visitor, id string, path string) (containers.Spot, error) {
	err := computer.signedIn(visitor)
	if err != nil {
		return containers.Spot{}, err
	}
	root, err := computer.places.computer.Root(strings.TrimPrefix(id, computer.places.computer.Prefix()))
	if err != nil {
		return containers.Spot{}, err
	}
	return computer.open(root, path)
}

func (computer ComputerPlaces) Items(visitor Visitor, id string, path string) (browse.FolderView, error) {
	spot, err := computer.Spot(visitor, id, path)
	if err != nil {
		return browse.FolderView{}, err
	}
	view, err := containers.NewFolders(computer.Private(spot.Root)).Read(spot.Root, path)
	view.ReadOnly = true
	return view, err
}

func (computer ComputerPlaces) Refusal(visitor Visitor) error {
	err := computer.signedIn(visitor)
	if err != nil {
		return err
	}
	return problem.Messages{}.ComputerReadOnly()
}

func (computer ComputerPlaces) Private(root string) browse.PrivateFolders {
	drives := slices.Concat(computer.places.volumes.MountPaths(), computer.places.catalog.KnownDrives(), []string{root})
	return browse.NewPrivateFolders(computer.vaultsOf(drives)).WithSystemAreas()
}

func (ComputerPlaces) vaultsOf(drives []string) []string {
	vaults := make([]string, 0, len(drives))
	for _, drive := range drives {
		vaults = append(vaults, accounts.VaultFolder{}.OnDrive(drive))
	}
	return vaults
}

func (computer ComputerPlaces) signedIn(visitor Visitor) error {
	if !visitor.IsMachine() {
		return problem.Messages{}.AdminOnly()
	}
	return nil
}

func (computer ComputerPlaces) open(root string, path string) (containers.Spot, error) {
	if computer.Private(root).Covers(root, path) {
		return containers.Spot{}, problem.Messages{}.FolderMissing()
	}
	return containers.Spot{Root: root, Rest: path}, nil
}
