package caller

type Who struct {
	Name    string
	Admin   bool
	Problem string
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
	if who.Admin {
		return []string{who.AdminRole()}
	}
	return []string{who.PersonRole()}
}
