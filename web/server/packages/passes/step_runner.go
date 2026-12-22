package passes

import (
	"crypto/md5"
	"encoding/hex"
	"errors"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"strings"

	"wharf/remote"
)

type stepRunner struct {
	root    string
	files   remote.FileStore
	bin     TrashBin
	present func() error
}

func (runner stepRunner) run(step passStep) stepResult {
	result, err := runner.works()[step.action()](step)
	result.path = step.path
	return runner.withProblem(result, err)
}

func (runner stepRunner) works() map[string]func(passStep) (stepResult, error) {
	return map[string]func(passStep) (stepResult, error){
		stepAction{}.upload():  runner.upload,
		stepAction{}.trash():   runner.trash,
		stepAction{}.compare(): runner.compare,
		stepAction{}.forget(): func(passStep) (stepResult, error) {
			return stepResult{kind: stepResult{}.forgot()}, nil
		},
	}
}

func (stepRunner) withProblem(result stepResult, err error) stepResult {
	if err == nil {
		return result
	}
	kind := map[bool]string{true: result.skipped(), false: result.failed()}[errors.Is(err, changedMeanwhile{})]
	return stepResult{path: result.path, kind: kind, problem: err.Error()}
}

func (runner stepRunner) upload(step passStep) (stepResult, error) {
	err := runner.firstProblem([]func() error{
		func() error { return runner.sameLocal(step) },
		func() error { return runner.sameRemote(step) },
	})
	if err != nil {
		return stepResult{}, err
	}
	object, err := runner.files.Upload(step.path, runner.pathOf(step.path))
	if err != nil {
		return stepResult{}, err
	}
	return stepResult{kind: stepResult{}.uploaded(), file: SyncedFile{Local: step.local, Remote: object}}, runner.sameLocal(step)
}

func (runner stepRunner) trash(step passStep) (stepResult, error) {
	return stepResult{kind: stepResult{}.trashed()}, runner.firstProblem([]func() error{
		runner.present,
		func() error { return runner.sameLocal(step) },
		func() error { return runner.sameRemote(step) },
		func() error { return runner.files.Copy(step.path, runner.bin.PathFor(step.path)) },
		func() error { return runner.files.Delete(step.path) },
	})
}

func (runner stepRunner) compare(step passStep) (stepResult, error) {
	same, err := runner.sameContent(step)
	if err != nil {
		return stepResult{}, err
	}
	if !same {
		return runner.upload(step)
	}
	return stepResult{kind: stepResult{}.matched(), file: SyncedFile{Local: step.local, Remote: step.remote}}, runner.sameLocal(step)
}

func (runner stepRunner) sameContent(step passStep) (bool, error) {
	expected := strings.ToLower(strings.Trim(step.remote.Tag, `"`))
	if step.local.Size != step.remote.Size || !runner.plainDigest(expected) {
		return false, nil
	}
	digest, err := runner.digestOf(runner.pathOf(step.path))
	return digest == expected, err
}

func (stepRunner) plainDigest(text string) bool {
	_, err := hex.DecodeString(text)
	return err == nil && len(text) == hex.EncodedLen(md5.Size)
}

func (stepRunner) digestOf(path string) (string, error) {
	file, err := os.Open(path)
	if err != nil {
		return "", err
	}
	defer file.Close()
	digest := md5.New()
	_, err = io.Copy(digest, file)
	return hex.EncodeToString(digest.Sum(nil)), err
}

func (stepRunner) firstProblem(checks []func() error) error {
	for _, check := range checks {
		if err := check(); err != nil {
			return err
		}
	}
	return nil
}

func (runner stepRunner) pathOf(path string) string {
	return filepath.Join(runner.root, filepath.FromSlash(path))
}

func (runner stepRunner) sameLocal(step passStep) error {
	file, present, err := runner.localNow(step.path)
	if err != nil {
		return err
	}
	return runner.unlessSame(present == step.hasLocal && file == step.local)
}

func (runner stepRunner) localNow(path string) (LocalFile, bool, error) {
	about, err := os.Lstat(runner.pathOf(path))
	if errors.Is(err, fs.ErrNotExist) {
		return LocalFile{}, false, nil
	}
	if err != nil || !about.Mode().IsRegular() {
		return LocalFile{}, false, err
	}
	return LocalFile{}.Of(about), true, nil
}

func (runner stepRunner) sameRemote(step passStep) error {
	object, present, err := runner.files.Head(step.path)
	if err != nil {
		return err
	}
	return runner.unlessSame(present == step.hasRemote && object == step.remote)
}

func (stepRunner) unlessSame(same bool) error {
	if !same {
		return changedMeanwhile{}
	}
	return nil
}
