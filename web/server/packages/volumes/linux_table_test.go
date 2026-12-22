package volumes_test

import (
	"testing"

	"wharf/testkit"
	"wharf/volumes"
)

func TestOnlyNetworkMountsAreRead(t *testing.T) {
	text := "/dev/sda1 / ext4 rw 0 0\nserver:/haven /mnt/haven nfs4 rw 0 0\n//nas/My\\040Files /mnt/My\\040Files cifs rw 0 0\nshort line\n"
	found := volumes.LinuxTable{}.NetworkPaths(text)
	testkit.NewCheck(t).True(len(found) == 2)
	testkit.NewCheck(t).Equal("/mnt/haven", found[0])
	testkit.NewCheck(t).Equal("/mnt/My Files", found[1])
}
