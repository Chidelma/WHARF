package testkit

import "testing"

type Check struct {
	test *testing.T
}

func NewCheck(test *testing.T) Check {
	return Check{test: test}
}

func (check Check) True(value bool) {
	check.test.Helper()
	if !value {
		check.test.Fatal("expected true")
	}
}

func (check Check) NoError(err error) {
	check.test.Helper()
	if err != nil {
		check.test.Fatal(err)
	}
}

func (check Check) Equal(want string, got string) {
	check.test.Helper()
	if want != got {
		check.test.Fatalf("want %q, got %q", want, got)
	}
}
