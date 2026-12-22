import (
	"net/http"

	"wharf/caller"
)

// @IdentityProvider
type WharfIdentityProvider struct {
}

func (provider *WharfIdentityProvider) Identify(request *http.Request) *Identity {
	return provider.identityOf(caller.FromRequest(request))
}

func (provider *WharfIdentityProvider) identityOf(who caller.Who) *Identity {
	if !who.Known() {
		return nil
	}
	return &Identity{User: who.User(), Roles: who.Roles()}
}
