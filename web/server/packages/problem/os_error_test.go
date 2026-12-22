package problem_test

import (
	"errors"
	"os"
	"testing"

	"wharf/problem"
	"wharf/testkit"
)

func TestAnOsErrorReadsLikeTheRustServer(t *testing.T) {
	err := os.Mkdir("/no/such/folder/here", 0o755)
	testkit.NewCheck(t).Equal("No such file or directory (os error 2)", problem.OsError{}.Text(err))
}

func TestAnotherErrorKeepsItsText(t *testing.T) {
	testkit.NewCheck(t).Equal("broken", problem.OsError{}.Text(errors.New("broken")))
}
