package passes

import (
	"context"
	"maps"
	"slices"

	"wharf/remote"
)

type RestorePass struct {
	Root     string
	Files    remote.FileStore
	Rules    IgnoreRules
	Record   RecordFile
	Present  func() error
	Progress func(done uint64, total uint64)
}

func (pass RestorePass) Run(waiting context.Context) (PassReport, error) {
	err := pass.Present()
	if err != nil {
		return PassReport{}, err
	}
	objects, err := pass.Files.List()
	if err != nil {
		return PassReport{}, err
	}
	source := planSource{objects: objects, rules: pass.Rules}
	known := source.known()
	clashes := source.clashes(known)
	report := PassReport{Clashes: clashes, Skipped: SyncPass{}.unsafeKeys(objects)}
	return pass.workOff(waiting, pass.steps(objects, known, clashes), report)
}

func (RestorePass) steps(objects map[string]remote.StoredObject, known []string, clashes []string) []passStep {
	wanted := maps.Clone(objects)
	maps.DeleteFunc(wanted, func(path string, _ remote.StoredObject) bool {
		_, found := slices.BinarySearch(known, path)
		_, clashing := slices.BinarySearch(clashes, path)
		return !found || clashing
	})
	steps := []passStep{}
	for _, path := range slices.Sorted(maps.Keys(wanted)) {
		steps = append(steps, passStep{path: path, remote: wanted[path], hasRemote: true})
	}
	return steps
}

func (pass RestorePass) workOff(waiting context.Context, steps []passStep, report PassReport) (PassReport, error) {
	restore := restoreStep{runner: stepRunner{root: pass.Root, files: pass.Files, present: pass.Present}}
	total := uint64(len(steps))
	pass.Progress(0, total)
	desk := passDesk{
		work: restore.run, record: pass.Record, files: map[string]SyncedFile{}, report: &report,
		progress: func(done int) { pass.Progress(uint64(done), total) },
	}
	err := desk.workAll(waiting, steps)
	if err != nil {
		return report, err
	}
	return report, pass.Present()
}
