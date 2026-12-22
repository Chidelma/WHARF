package s3

import (
	"errors"
	"fmt"
	"net/http"
)

type Faults struct{}

func (faults Faults) denied(message string) Fault {
	return Fault{Code: "AccessDenied", Status: http.StatusForbidden, Message: message}
}

func (faults Faults) argument(message string) Fault {
	return Fault{Code: "InvalidArgument", Status: http.StatusBadRequest, Message: message}
}

func (faults Faults) NoSuchKey() Fault {
	return Fault{Code: "NoSuchKey", Status: http.StatusNotFound, Message: "The specified key does not exist."}
}

func (faults Faults) AccessDenied() Fault {
	return faults.denied("Access Denied.")
}

func (faults Faults) UnsignedHeaders() Fault {
	return faults.denied("The host header and every x-amz header of a request must be signed.")
}

func (faults Faults) LinkEnded() Fault {
	return faults.denied("Request has expired")
}

func (faults Faults) AddressRefused(app string, address string) Fault {
	return faults.denied(fmt.Sprintf("The security group %s does not allow the address %s.", app, address))
}

func (Faults) NotImplemented() Fault {
	return Fault{Code: "NotImplemented", Status: http.StatusNotImplemented, Message: "This request is not supported by Wharf yet."}
}

func (faults Faults) BadToken() Fault {
	return faults.argument("The continuation token is not valid.")
}

func (faults Faults) BadMaxKeys() Fault {
	return faults.argument("max-keys must be a number.")
}

func (faults Faults) BadPayload() Fault {
	return faults.argument("x-amz-content-sha256 must be UNSIGNED-PAYLOAD, a known STREAMING value or a SHA-256 hash.")
}

func (Faults) OldSignature() Fault {
	return Fault{Code: "InvalidRequest", Status: http.StatusBadRequest, Message: "Please use AWS4-HMAC-SHA256."}
}

func (Faults) BadAuthorization() Fault {
	return Fault{Code: "AuthorizationHeaderMalformed", Status: http.StatusBadRequest, Message: "The authorization of this request is not complete or not well-formed."}
}

func (Faults) UnknownKey() Fault {
	return Fault{Code: "InvalidAccessKeyId", Status: http.StatusForbidden, Message: "The access key does not exist. Ask the admin of this server for a key."}
}

func (Faults) BadSignature() Fault {
	return Fault{Code: "SignatureDoesNotMatch", Status: http.StatusForbidden, Message: "The signature does not match. Check the secret key and the signing method."}
}

func (Faults) TimeSkewed() Fault {
	return Fault{Code: "RequestTimeTooSkewed", Status: http.StatusForbidden, Message: "The difference between the request time and the time of this server is too large."}
}

func (Faults) DriveAway() Fault {
	return Fault{Code: "ServiceUnavailable", Status: http.StatusServiceUnavailable, Message: "The drive of this app is not connected to the server now. Try again later."}
}

func (Faults) Internal(err error) Fault {
	return Fault{Code: "InternalError", Status: http.StatusInternalServerError, Message: err.Error()}
}

func (faults Faults) Of(err error) Fault {
	return faults.known(err)
}

func (faults Faults) known(err error) Fault {
	var fault Fault
	if errors.As(err, &fault) {
		return fault
	}
	return faults.Internal(err)
}
