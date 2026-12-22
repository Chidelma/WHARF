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

func (test *WharfIdentityProviderTest) TestASignedS3RequestIsNotAPerson() {
	request := httptest.NewRequest(http.MethodGet, "/demo", nil)
	request.Header.Set("Authorization", "AWS4-HMAC-SHA256 Credential=x")
	Assert.IsTrue((&WharfIdentityProvider{}).Identify(request) == nil)
}
