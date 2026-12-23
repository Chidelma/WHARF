package s3

import (
	"errors"
	"fmt"
	"net/http"
	"syscall"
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

func (faults Faults) invalid(code string, message string) Fault {
	return Fault{Code: code, Status: http.StatusBadRequest, Message: message}
}

func (faults Faults) BadDigest() Fault {
	return faults.invalid("BadDigest", "The Content-MD5 you specified did not match what we received.")
}

func (faults Faults) IncompleteBody() Fault {
	return faults.invalid("IncompleteBody", "You did not provide the number of bytes specified by the Content-Length.")
}

func (faults Faults) BodyHashMismatch() Fault {
	return faults.invalid("XAmzContentSHA256Mismatch", "The body does not match x-amz-content-sha256.")
}

func (faults Faults) MalformedXML() Fault {
	return faults.invalid("MalformedXML", "The XML you provided was not well-formed.")
}

func (faults Faults) InvalidPart() Fault {
	return faults.invalid("InvalidPart", "One or more of the specified parts could not be found or did not match.")
}

func (faults Faults) InvalidPartOrder() Fault {
	return faults.invalid("InvalidPartOrder", "The list of parts was not in ascending order.")
}

func (faults Faults) MetadataTooLarge() Fault {
	return faults.invalid("MetadataTooLarge", "Your metadata headers exceed the maximum allowed metadata size.")
}

func (faults Faults) TooLarge(message string) Fault {
	return faults.invalid("EntityTooLarge", message)
}

func (faults Faults) BadContentMD5() Fault {
	return faults.argument("Content-MD5 is not valid.")
}

func (faults Faults) BadKeyName() Fault {
	return faults.argument("This key holds a name that cannot be used on a drive.")
}

func (faults Faults) MissingCopySource() Fault {
	return faults.argument("The copy source is missing.")
}

func (faults Faults) BadCopySource() Fault {
	return faults.argument("The copy source must be bucket/key.")
}

func (faults Faults) BadCopyRange() Fault {
	return faults.argument("The copy source range must be bytes=first-last.")
}

func (faults Faults) RangePastEnd() Fault {
	return faults.argument("The range is past the end of the file.")
}

func (faults Faults) PartNotNumber() Fault {
	return faults.argument("Part number must be a number.")
}

func (faults Faults) BadPartNumber() Fault {
	return faults.argument("Part number must be from 1 to 10000.")
}

func (faults Faults) FolderWithBody() Fault {
	return faults.argument("A key that ends with / names a folder and must have no content.")
}

func (faults Faults) CopyOntoItself() Fault {
	return faults.invalid("InvalidRequest", "This copy request is not allowed because it copies an object to itself without changing its metadata.")
}

func (Faults) NoSuchUpload() Fault {
	return Fault{Code: "NoSuchUpload", Status: http.StatusNotFound, Message: "The specified multipart upload does not exist."}
}

func (Faults) NameInUse(message string) Fault {
	return Fault{Code: "XWharfNameInUse", Status: http.StatusConflict, Message: message}
}

func (Faults) BucketAlreadyOwnedByYou() Fault {
	return Fault{Code: "BucketAlreadyOwnedByYou", Status: http.StatusConflict, Message: "This bucket is already yours."}
}

func (Faults) MissingContentLength() Fault {
	return Fault{Code: "MissingContentLength", Status: http.StatusLengthRequired, Message: "You must provide the Content-Length header."}
}

func (faults Faults) NoRoom(used string, limit string) Fault {
	return Fault{Code: "QuotaExceeded", Status: http.StatusForbidden, Message: "This app has no room left: " + used + " of " + limit + " are used."}
}

func (Faults) DriveFull() Fault {
	return Fault{Code: "XWharfDriveFull", Status: http.StatusInsufficientStorage, Message: "The drive is full."}
}

func (faults Faults) Of(err error) Fault {
	return faults.known(faults.full(err))
}

func (faults Faults) full(err error) error {
	if errors.Is(err, syscall.ENOSPC) {
		return faults.DriveFull()
	}
	return err
}

func (faults Faults) known(err error) Fault {
	var fault Fault
	if errors.As(err, &fault) {
		return fault
	}
	return faults.Internal(err)
}
