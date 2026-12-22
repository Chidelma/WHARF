package caller

import (
	"os"
	"path/filepath"
	"testing"

	"wharf/testkit"
)

func TestAKeyMadeAtTheSameTimeByAnotherVisitIsKept(t *testing.T) {
	path := filepath.Join(t.TempDir(), "admin.key")
	os.WriteFile(path, []byte("wharf_other\n"), 0o600)
	text, err := MachineKey{}.make(path)
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).Equal("wharf_other\n", text)
}
