package uploads

import (
	"slices"

	"wharf/problem"
)

type ClashRule string

func (ClashRule) Ask() ClashRule {
	return "ask"
}

func (ClashRule) Skip() ClashRule {
	return "skip"
}

func (ClashRule) Replace() ClashRule {
	return "replace"
}

func (ClashRule) KeepBoth() ClashRule {
	return "keep_both"
}

func (rule ClashRule) Known() (ClashRule, error) {
	return rule.known(rule.orAsk())
}

func (rule ClashRule) orAsk() ClashRule {
	if rule == "" {
		return rule.Ask()
	}
	return rule
}

func (rule ClashRule) known(chosen ClashRule) (ClashRule, error) {
	if !slices.Contains([]ClashRule{rule.Ask(), rule.Skip(), rule.Replace(), rule.KeepBoth()}, chosen) {
		return "", problem.Messages{}.BadClashRule()
	}
	return chosen, nil
}
