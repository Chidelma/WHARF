// @TestSetup
type WharfTestSetup struct{}

func (WharfTestSetup) Configure(execution *BehaviorExecution) (*BehaviorConfiguration, error) {
	return NewBehaviorConfiguration(), nil
}
