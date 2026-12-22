import (
	"net/http"
	"net/http/httptest"
)

// @Test(WharfTestSetup, {"partition":"tests"})
type WharfIdentityProviderTest struct {
	behaviors *BehaviorContext
}

func (test *WharfIdentityProviderTest) TestIdentifyWithoutSettingsKnowsNobody() {
	request := httptest.NewRequest(http.MethodGet, "/api/session", nil)
	Assert.IsTrue((&WharfIdentityProvider{}).Identify(request) == nil)
}
