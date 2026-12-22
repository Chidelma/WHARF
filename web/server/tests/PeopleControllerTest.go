import (
	"errors"
	"os"
	"path/filepath"

	"wharf/people"
	"wharf/problem"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type PeopleControllerTest struct {
	behaviors *BehaviorContext
}

func (test *PeopleControllerTest) useTestPeople() {
	folder, _ := os.MkdirTemp("", "wharf-people-test")
	settingsFile := filepath.Join(folder, "server.json")
	_ = os.WriteFile(settingsFile, []byte(`{"people":{"drives":["/nowhere"]}}`), 0o600)
	_ = os.WriteFile(filepath.Join(folder, "accounts.json"), []byte(`{"accounts":[{"name":"Ada","admin":false}]}`), 0o600)
	os.Setenv("HOME", folder)
	os.Setenv("WHARF_CONFIG", settingsFile)
}

func (test *PeopleControllerTest) isMissing(err error) bool {
	var missing *problem.NotFound
	return errors.As(err, &missing)
}

func (test *PeopleControllerTest) TestTheReportListsThePeople() {
	test.useTestPeople()
	report, err := (&PeopleController{}).GetSettings()
	Assert.IsTrue(err == nil)
	Assert.Equals("Ada", report.People[0].Name)
}

func (test *PeopleControllerTest) TestADriveThatIsNotConnectedCannotBeOpened() {
	test.useTestPeople()
	_, err := (&PeopleController{}).PostDrive("0123456789abcdef", PeopleDriveRequest{Open: true})
	Assert.IsTrue(test.isMissing(err))
}

func (test *PeopleControllerTest) TestTheLargestFileIsSaved() {
	test.useTestPeople()
	bytes := int64(10)
	report, err := (&PeopleController{}).PostLimits(PeopleLimitsRequest{FileBytes: &bytes})
	Assert.IsTrue(err == nil)
	Assert.IsTrue(*report.Limits.FileBytes == 10)
}

func (test *PeopleControllerTest) TestAPersonIsMadeAnAdmin() {
	test.useTestPeople()
	report, err := (&PeopleController{}).PostAdmin(people.VaultKey{}.Of("Ada"), AdminRequest{Admin: true})
	Assert.IsTrue(err == nil)
	Assert.IsTrue(report.People[0].Admin)
}

func (test *PeopleControllerTest) TestAPersonIsRemoved() {
	test.useTestPeople()
	report, err := (&PeopleController{}).DeletePerson(people.VaultKey{}.Of("Ada"))
	Assert.IsTrue(err == nil)
	Assert.IsTrue(len(report.People) == 0)
}
