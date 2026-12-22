package passes

import (
	"context"
	"time"

	"wharf/remote"
)

type SyncPass struct {
	Root         string
	Files        remote.FileStore
	Rules        IgnoreRules
	Record       RecordFile
	AllowDeletes bool
	Now          time.Time
	Present      func() error
}

func (pass SyncPass) Run(waiting context.Context) (PassReport, error) {
	scan, err := NewFolderWalk(pass.Root, pass.Rules).Run(waiting)
	if err != nil {
		return PassReport{}, err
	}
	err = pass.Present()
	if err != nil {
		return PassReport{}, err
	}
	objects, err := pass.Files.List()
	if err != nil {
		return PassReport{}, err
	}
	record, err := pass.Record.Load()
	if err != nil {
		return PassReport{}, err
	}
	source := planSource{scan: scan, objects: objects, record: record, rules: pass.Rules}
	plan := source.plan()
	report := PassReport{Clashes: plan.clashes, Skipped: append(scan.Skipped, pass.unsafeKeys(objects)...)}
	err = deleteGuard{allowed: pass.AllowDeletes}.check(len(plan.withTrash(true)), len(record))
	if err != nil {
		return report, err
	}
	return pass.workOff(waiting, source, plan, report)
}

func (SyncPass) unsafeKeys(objects map[string]remote.StoredObject) []string {
	skipped := []string{}
	for key := range objects {
		skipped = append(skipped, map[bool][]string{false: {key + ": the object key is not a safe file path"}}[SafePath{}.Allows(key)]...)
	}
	return skipped
}

func (pass SyncPass) workOff(waiting context.Context, source planSource, plan passPlan, report PassReport) (PassReport, error) {
	runner := stepRunner{root: pass.Root, files: pass.Files, bin: NewTrashBin(pass.Now), present: pass.Present}
	desk := passDesk{work: runner.run, progress: func(int) {}, record: pass.Record, files: source.record, report: &report}
	err := desk.workAll(waiting, plan.withTrash(false))
	if err != nil {
		return report, err
	}
	err = desk.workAll(waiting, plan.withTrash(true))
	if err != nil {
		return report, err
	}
	pass.purge(waiting, runner, source.objects, &report)
	return report, waiting.Err()
}

func (SyncPass) purge(waiting context.Context, runner stepRunner, objects map[string]remote.StoredObject, report *PassReport) {
	for path := range objects {
		if waiting.Err() == nil && runner.bin.Expired(path) {
			report.addPurge(path, runner.files.Delete(path))
		}
	}
}
