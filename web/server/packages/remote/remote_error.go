package remote

import (
	"fmt"
	"slices"
)

type RemoteError struct {
	Action      string
	Status      int
	Code        string
	Unreachable bool
	Detail      string
}

func (problem *RemoteError) Error() string {
	return fmt.Sprintf("the storage service refused to %s: status %d %s %s", problem.Action, problem.Status, problem.Code, problem.Detail)
}

func (RemoteError) unreachable() string {
	return "Wharf could not reach the endpoint. Check the address and that the storage service is running"
}

func (RemoteError) wrongKeys() string {
	return "The storage service did not accept the keys. Check the access key ID and the secret access key"
}

func (RemoteError) notAllowed() string {
	return "The keys work, but they are not allowed to use this bucket"
}

func (RemoteError) nameTaken() string {
	return "Another account already uses this bucket name. Choose another name"
}

func (RemoteError) keysOrAccess() string {
	return "The storage service did not accept the keys, or they may not use this bucket. Check the access key ID and the secret access key"
}

func (RemoteError) otherRegion() string {
	return "The bucket is in another region. Enter the bucket's region"
}

func (RemoteError) other() string {
	return "The storage service refused the request. The server log has the details"
}

func (RemoteError) movedStatus() int {
	return 301
}

func (RemoteError) refusedStatus() int {
	return 403
}

func (problem *RemoteError) Sentence() string {
	sentences := map[string]string{
		"InvalidAccessKeyId":    problem.wrongKeys(),
		"SignatureDoesNotMatch": problem.wrongKeys(),
		"AccessDenied":          problem.notAllowed(),
		"BucketAlreadyExists":   problem.nameTaken(),
		"InvalidBucketName":     problem.nameTaken(),
		"PermanentRedirect":     problem.otherRegion(),
	}
	return problem.firstOf([]string{problem.reachSentence(), sentences[problem.Code], problem.statusSentence()})
}

func (problem *RemoteError) reachSentence() string {
	if problem.Unreachable {
		return problem.unreachable()
	}
	return ""
}

func (problem *RemoteError) statusSentence() string {
	sentences := map[int]string{problem.movedStatus(): problem.otherRegion(), problem.refusedStatus(): problem.keysOrAccess()}
	return sentences[problem.Status]
}

func (problem *RemoteError) firstOf(sentences []string) string {
	index := slices.IndexFunc(sentences, func(sentence string) bool {
		return sentence != ""
	})
	if index < 0 {
		return problem.other()
	}
	return sentences[index]
}
