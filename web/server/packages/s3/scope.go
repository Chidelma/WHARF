package s3

import (
	"slices"
	"strings"
)

type Scope struct {
	AccessKey string
	Date      string
	Region    string
}

func (Scope) partCount() int {
	return 5
}

func (Scope) ending() []string {
	return []string{"s3", "aws4_request"}
}

func (Scope) separator() string {
	return "/"
}

func ParseScope(credential string) (Scope, error) {
	return Scope{}.parsed(strings.Split(credential, Scope{}.separator()))
}

func (scope Scope) Steps() []string {
	return append([]string{scope.Date, scope.Region}, scope.ending()...)
}

func (scope Scope) Text() string {
	return strings.Join(scope.Steps(), scope.separator())
}

func (scope Scope) parsed(parts []string) (Scope, error) {
	ending := scope.ending()
	if len(parts) != scope.partCount() || !slices.Equal(parts[len(parts)-len(ending):], ending) {
		return Scope{}, Faults{}.BadAuthorization()
	}
	return Scope{AccessKey: parts[0], Date: parts[1], Region: parts[2]}, nil
}
