package passes

type stepAction struct{}

func (stepAction) nothing() string {
	return "nothing"
}

func (stepAction) upload() string {
	return "upload"
}

func (stepAction) trash() string {
	return "trash"
}

func (stepAction) forget() string {
	return "forget"
}

func (stepAction) compare() string {
	return "compare"
}
