import (
	"net/http"

	"wharf/caller"
	"wharf/people"
	"wharf/s3"
)

// @IdentityProvider
type WharfIdentityProvider struct {
}

func (provider *WharfIdentityProvider) Identify(request *http.Request) *Identity {
	return provider.identityOf(provider.whoOf(request))
}

func (provider *WharfIdentityProvider) whoOf(request *http.Request) caller.Who {
	if (s3.SignedMark{}).Present(request) {
		return s3.OpenGateway().KeyHolder(request)
	}
	return people.FromRequest(request)
}

func (provider *WharfIdentityProvider) identityOf(who caller.Who) *Identity {
	if !who.Known() {
		return nil
	}
	return &Identity{User: who.User(), Roles: who.Roles(), Name: who.Name}
}
