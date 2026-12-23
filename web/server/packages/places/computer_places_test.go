package places_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"wharf/drives"
	"wharf/places"
	"wharf/problem"
	"wharf/settings"
	"wharf/testkit"
	"wharf/volumes"
)

type computerSetup struct {
	places places.Places
	root   string
	id     string
}

func atComputer(t *testing.T) computerSetup {
	found, _ := setUp(t, "read-write")
	root := t.TempDir()
	os.MkdirAll(filepath.Join(root, "Vaults", "ada"), 0o755)
	os.WriteFile(filepath.Join(root, "notes.txt"), []byte("on the computer"), 0o644)
	computer := volumes.NewComputerVolumes(fixedMounts{paths: []string{root}}, noSpace{}, time.Second, "Main disk")
	return computerSetup{places: found.WithComputer(computer), root: root, id: "computer-" + drives.DriveKey{}.Of(root)}
}

func signedIn() places.Visitor {
	return places.Visitor{Roles: []string{"Admin", "Machine"}}
}

func isForbidden(err error) bool {
	var refused *problem.Forbidden
	return errors.As(err, &refused)
}

func isMissing(err error) bool {
	var missing *problem.NotFound
	return errors.As(err, &missing)
}

func TestTheComputerDrivesAreListedOnlyAfterTheSignIn(t *testing.T) {
	setup := atComputer(t)
	testkit.NewCheck(t).True(len(setup.places.Drives(signedIn())) == 2)
	testkit.NewCheck(t).True(len(setup.places.Drives(admin())) == 1)
}

func TestAComputerDriveIsReadOnlyAndHidesItsVaults(t *testing.T) {
	setup := atComputer(t)
	view, err := setup.places.Items(signedIn(), setup.id, "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(view.ReadOnly && len(view.Items) == 1)
	testkit.NewCheck(t).Equal("notes.txt", view.Items[0].Name)
	_, err = setup.places.Items(signedIn(), setup.id, "Vaults/ada")
	testkit.NewCheck(t).True(isMissing(err))
}

func TestVaultsOfADriveThatIsNoLongerSharedStayClosed(t *testing.T) {
	setup := atComputer(t)
	unshared := filepath.Join(setup.root, "unshared")
	os.MkdirAll(filepath.Join(unshared, "Vaults", "ada"), 0o755)
	found := settings.ServerSettings{People: settings.PeopleSetup{Drives: []string{unshared}}}
	list := volumes.NewVolumeList(fixedMounts{}, noSpace{}, time.Second)
	computer := volumes.NewComputerVolumes(fixedMounts{paths: []string{setup.root}}, noSpace{}, time.Second, "Main disk")
	_, err := places.New(found, list).WithComputer(computer).Items(signedIn(), setup.id, "unshared/Vaults/ada")
	testkit.NewCheck(t).True(isMissing(err))
}

func TestVaultsOfEveryNetworkDriveStayClosed(t *testing.T) {
	setup := atComputer(t)
	network := filepath.Join(setup.root, "network")
	os.MkdirAll(filepath.Join(network, "Vaults", "ada"), 0o755)
	list := volumes.NewVolumeList(fixedMounts{paths: []string{network}}, noSpace{}, time.Second)
	computer := volumes.NewComputerVolumes(fixedMounts{paths: []string{setup.root}}, noSpace{}, time.Second, "Main disk")
	_, err := places.New(settings.ServerSettings{}, list).WithComputer(computer).Items(signedIn(), setup.id, "network/Vaults/ada")
	testkit.NewCheck(t).True(isMissing(err))
}

func TestAComputerFileCanBeReadAndSearchedAndZipped(t *testing.T) {
	setup := atComputer(t)
	text, err := setup.places.Spots().Text(signedIn(), setup.id, "notes.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(strings.Contains(text.Text, "on the computer"))
	zipped, err := setup.places.Zipping().Folder(signedIn(), setup.id, "")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(zipped.StatusCode == 200)
	many, err := setup.places.Zipping().Many(signedIn(), setup.id, "", "notes.txt")
	testkit.NewCheck(t).NoError(err)
	testkit.NewCheck(t).True(many.StatusCode == 200)
}

func TestAnAdminWhoDidNotSignInCannotOpenAComputerDrive(t *testing.T) {
	setup := atComputer(t)
	_, err := setup.places.Items(admin(), setup.id, "")
	testkit.NewCheck(t).True(isForbidden(err))
	_, err = setup.places.Writes().Write(admin(), setup.id, "")
	testkit.NewCheck(t).True(isForbidden(err))
}

func TestNothingOnAComputerDriveCanBeChanged(t *testing.T) {
	setup := atComputer(t)
	_, err := setup.places.Edits().NewFolder(signedIn(), setup.id, "", "New")
	testkit.NewCheck(t).True(isForbidden(err))
	testkit.NewCheck(t).Equal("the drives of this computer are read only in Wharf", err.Error())
	_, err = setup.places.Edits().Trash(signedIn(), setup.id, []string{"notes.txt"})
	testkit.NewCheck(t).True(isForbidden(err))
}

func TestAnUnknownComputerDriveIsRefused(t *testing.T) {
	setup := atComputer(t)
	_, err := setup.places.Items(signedIn(), "computer-nothing", "")
	testkit.NewCheck(t).True(isMissing(err))
}
