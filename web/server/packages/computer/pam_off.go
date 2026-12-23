//go:build !(cgo && (darwin || linux))

package computer

type Pam struct{}

func (Pam) Present() bool {
	return false
}

func (Pam) Check(string, string) bool {
	return false
}
