package remote_test

import (
	"strings"
	"testing"

	"wharf/remote"
	"wharf/testkit"
)

func sentenceOf(problem remote.RemoteError) string {
	return problem.Sentence()
}

func TestAnUnreachableEndpointHasItsSentence(t *testing.T) {
	testkit.NewCheck(t).True(strings.HasPrefix(sentenceOf(remote.RemoteError{Unreachable: true}), "Wharf could not reach the endpoint"))
}

func TestWrongKeysHaveTheirSentence(t *testing.T) {
	testkit.NewCheck(t).True(strings.HasPrefix(sentenceOf(remote.RemoteError{Status: 403, Code: "InvalidAccessKeyId"}), "The storage service did not accept the keys. Check"))
	testkit.NewCheck(t).True(strings.HasPrefix(sentenceOf(remote.RemoteError{Status: 403, Code: "SignatureDoesNotMatch"}), "The storage service did not accept the keys. Check"))
}

func TestRefusedAccessHasItsSentence(t *testing.T) {
	testkit.NewCheck(t).Equal("The keys work, but they are not allowed to use this bucket", sentenceOf(remote.RemoteError{Status: 403, Code: "AccessDenied"}))
	testkit.NewCheck(t).True(strings.Contains(sentenceOf(remote.RemoteError{Status: 403}), "or they may not use this bucket"))
}

func TestATakenNameHasItsSentence(t *testing.T) {
	testkit.NewCheck(t).True(strings.HasPrefix(sentenceOf(remote.RemoteError{Status: 409, Code: "BucketAlreadyExists"}), "Another account"))
	testkit.NewCheck(t).True(strings.HasPrefix(sentenceOf(remote.RemoteError{Status: 400, Code: "InvalidBucketName"}), "Another account"))
}

func TestAnotherRegionHasItsSentence(t *testing.T) {
	testkit.NewCheck(t).True(strings.HasPrefix(sentenceOf(remote.RemoteError{Status: 301, Code: "PermanentRedirect"}), "The bucket is in another region"))
	testkit.NewCheck(t).True(strings.HasPrefix(sentenceOf(remote.RemoteError{Status: 301}), "The bucket is in another region"))
}

func TestOtherRefusalsPointToTheLog(t *testing.T) {
	problem := &remote.RemoteError{Action: "list", Status: 500, Code: "InternalError", Detail: "busy"}
	testkit.NewCheck(t).True(strings.HasPrefix(problem.Sentence(), "The storage service refused the request"))
	testkit.NewCheck(t).Equal("the storage service refused to list: status 500 InternalError busy", problem.Error())
}
