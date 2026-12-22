package zips

import (
	"slices"
	"strings"

	"wharf/problem"
)

type ChosenNames struct{}

func (ChosenNames) separator() string {
	return "/"
}

func (ChosenNames) most() int {
	return 10_000
}

func (chosen ChosenNames) Parse(text string) ([]string, error) {
	names := chosen.present(text)
	return names, chosen.checkCount(len(names))
}

func (chosen ChosenNames) present(text string) []string {
	names := strings.Split(text, chosen.separator())
	slices.Sort(names)
	return slices.DeleteFunc(slices.Compact(names), chosen.empty)
}

func (ChosenNames) empty(name string) bool {
	return name == ""
}

func (chosen ChosenNames) checkCount(count int) error {
	switch {
	case count == 0:
		return problem.Messages{}.BadName()
	case count > chosen.most():
		return problem.Messages{}.TooManyForZip()
	}
	return nil
}
