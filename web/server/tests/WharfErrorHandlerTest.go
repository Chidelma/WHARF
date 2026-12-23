import "wharf/problem"

// @Test(WharfTestSetup, {"partition":"tests"})
type WharfErrorHandlerTest struct {
	behaviors *BehaviorContext
}

func (test *WharfErrorHandlerTest) TestMissingKeepsTheMessage() {
	Assert.Equals("gone", (&WharfErrorHandler{}).Missing(&problem.NotFound{Message: "gone"}).Message)
}

func (test *WharfErrorHandlerTest) TestRefusedKeepsTheMessage() {
	Assert.Equals("no", (&WharfErrorHandler{}).Refused(&problem.Forbidden{Message: "no"}).Message)
}

func (test *WharfErrorHandlerTest) TestNotAllowedKeepsTheMessage() {
	Assert.Equals("bad", (&WharfErrorHandler{}).NotAllowed(&problem.BadRequest{Message: "bad"}).Message)
}

func (test *WharfErrorHandlerTest) TestCannotReadKeepsTheMessage() {
	Assert.Equals("broken", (&WharfErrorHandler{}).CannotRead(&problem.Unreadable{Message: "broken"}).Message)
}

func (test *WharfErrorHandlerTest) TestSignInKeepsTheMessage() {
	Assert.Equals("sign in first", (&WharfErrorHandler{}).SignIn(&problem.Unauthorized{Message: "sign in first"}).Message)
}


func (test *WharfErrorHandlerTest) TestCannotOpenKeepsTheMessage() {
	Assert.Equals("too many", (&WharfErrorHandler{}).CannotOpen(&problem.Unopened{Message: "too many"}).Message)
}

func (test *WharfErrorHandlerTest) TestClashedKeepsTheNames() {
	answer := (&WharfErrorHandler{}).Clashed(&problem.Conflict{Message: "taken", Clashes: []string{"a.txt"}})
	Assert.Equals("taken", answer.Message)
	Assert.Equals("a.txt", answer.Clashes[0])
}

func (test *WharfErrorHandlerTest) TestStorageRefusedKeepsTheMessage() {
	answer := (&WharfErrorHandler{}).StorageRefused(&problem.BadGateway{Message: "far away"})
	Assert.Equals("far away", answer.Message)
}

func (test *WharfErrorHandlerTest) TestNoVisitorIsAskedToSignIn() {
	Assert.Equals("sign in first", (&WharfErrorHandler{}).NoVisitor(&NotSignedIn{}).Message)
}

func (test *WharfErrorHandlerTest) TestNoAdminIsToldSo() {
	Assert.Equals("only an admin can do this", (&WharfErrorHandler{}).NoAdmin(&RoleMissing{}).Message)
}

func (test *WharfErrorHandlerTest) TestTooBigKeepsTheMessage() {
	Assert.Equals("too big", (&WharfErrorHandler{}).TooBig(&problem.TooLarge{Message: "too big"}).Message)
}

func (test *WharfErrorHandlerTest) TestTooOftenKeepsTheMessage() {
	Assert.Equals("wait", (&WharfErrorHandler{}).TooOften(&problem.TooMany{Message: "wait"}).Message)
}
