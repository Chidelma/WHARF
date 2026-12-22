//go:build darwin

package s3_test

import (
	"fmt"
	"net/http"
	"os"
	"os/exec"
	"testing"

	"wharf/testkit"
)

func TestTheDetailsKeptOnTheFileItselfAreRead(t *testing.T) {
	set := newRig(t)
	path := set.write("tagged.txt", "x")
	info, err := os.Stat(path)
	testkit.NewCheck(t).NoError(err)
	record := fmt.Sprintf(`{"size":1,"modified":%d,"etag":"\"onfile\"","meta":{"x-amz-meta-from":"disk"}}`, info.ModTime().UnixNano())
	testkit.NewCheck(t).NoError(exec.Command("xattr", "-w", "user.wharf.s3", record, path).Run())
	testkit.NewCheck(t).NoError(os.Chtimes(path, info.ModTime(), info.ModTime()))
	got := set.object("/demo/tagged.txt")
	set.expect(got, http.StatusOK, "x")
	testkit.NewCheck(t).Equal(`"onfile"`, got.header.Get("Etag"))
	testkit.NewCheck(t).Equal("disk", got.header.Get("X-Amz-Meta-From"))
}
