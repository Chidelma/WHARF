package caller

type Who struct {
	Name    string
	Admin   bool
	Problem string
	Key     bool
	Machine bool
}

func (Who) adminUser() string {
	return "admin"
}

func (Who) AdminRole() string {
	return "Admin"
}

func (Who) PersonRole() string {
	return "Person"
}

func (Who) KeyRole() string {
	return "S3Key"
}

func (Who) MachineRole() string {
	return "Machine"
}

func (who Who) Known() bool {
	return who.Admin || who.Name != ""
}

func (who Who) User() string {
	if who.Name == "" {
		return who.adminUser()
	}
	return who.Name
}

func (who Who) Roles() []string {
	return append([]string{who.role()}, who.computerRoles()...)
}

func (who Who) computerRoles() []string {
	if !who.Machine {
		return []string{}
	}
	return []string{who.MachineRole()}
}

func (who Who) role() string {
	switch {
	case who.Admin:
		return who.AdminRole()
	case who.Key:
		return who.KeyRole()
	}
	return who.PersonRole()
}
