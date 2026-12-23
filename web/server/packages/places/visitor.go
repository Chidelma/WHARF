package places

import "slices"

type Visitor struct {
	Name  string
	Roles []string
}

func (Visitor) adminRole() string {
	return "Admin"
}

func (Visitor) machineRole() string {
	return "Machine"
}

func (visitor Visitor) IsMachine() bool {
	return slices.Contains(visitor.Roles, visitor.machineRole())
}

func (visitor Visitor) IsAdmin() bool {
	return slices.Contains(visitor.Roles, visitor.adminRole())
}

func (visitor Visitor) Named() bool {
	return visitor.Name != ""
}
