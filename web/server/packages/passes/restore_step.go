package passes

import (
	"os"
	"path/filepath"
)

type restoreStep struct {
	runner stepRunner
}

func (restoreStep) partEnding() string {
	return ".wharf-part"
}

func (restore restoreStep) run(step passStep) stepResult {
	result, err := restore.brought(step)
	result.path = step.path
	return restore.runner.withProblem(result, err)
}

func (restore restoreStep) brought(step passStep) (stepResult, error) {
	local, present, err := restore.runner.localNow(step.path)
	if err != nil {
		return stepResult{}, err
	}
	if present && local.Size == step.remote.Size {
		return restore.done(local, step), nil
	}
	return restore.downloaded(step)
}

func (restoreStep) done(local LocalFile, step passStep) stepResult {
	return stepResult{kind: stepResult{}.restored(), file: SyncedFile{Local: local, Remote: step.remote}}
}

func (restore restoreStep) downloaded(step passStep) (stepResult, error) {
	target := restore.runner.pathOf(step.path)
	part := target + restore.partEnding()
	err := restore.runner.firstProblem([]func() error{
		restore.runner.present,
		func() error { return os.MkdirAll(filepath.Dir(target), 0o777) },
		func() error { return restore.fetched(&step, part) },
		func() error { return os.Rename(part, target) },
	})
	if err != nil {
		return stepResult{}, err
	}
	return restore.recorded(step)
}

func (restore restoreStep) fetched(step *passStep, part string) error {
	object, err := restore.runner.files.Download(step.path, part)
	if err != nil {
		_ = os.Remove(part)
		return err
	}
	step.remote = object
	return nil
}

func (restore restoreStep) recorded(step passStep) (stepResult, error) {
	local, _, err := restore.runner.localNow(step.path)
	local.Size = step.remote.Size
	return restore.done(local, step), err
}
