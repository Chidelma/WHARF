package passes

type passPlan struct {
	steps   []passStep
	clashes []string
}

func (plan passPlan) withTrash(trash bool) []passStep {
	chosen := []passStep{}
	for _, step := range plan.steps {
		chosen = append(chosen, map[bool][]passStep{true: {step}}[(step.action() == stepAction{}.trash()) == trash]...)
	}
	return chosen
}
