package passes

import (
	"maps"
	"slices"
	"strings"

	"wharf/remote"
)

type planSource struct {
	scan    FolderScan
	objects map[string]remote.StoredObject
	record  map[string]SyncedFile
	rules   IgnoreRules
}

func (source planSource) plan() passPlan {
	known := source.known()
	clashes := source.clashes(known)
	steps := []passStep{}
	for _, path := range known {
		steps = append(steps, source.stepFor(path))
	}
	return passPlan{steps: source.needed(steps, clashes), clashes: clashes}
}

func (source planSource) known() []string {
	paths := map[string]bool{}
	for _, path := range slices.Concat(slices.Collect(maps.Keys(source.scan.Files)), slices.Collect(maps.Keys(source.objects)), slices.Collect(maps.Keys(source.record))) {
		paths[path] = true
	}
	return slices.DeleteFunc(slices.Sorted(maps.Keys(paths)), source.leftAlone)
}

func (source planSource) leftAlone(path string) bool {
	return !SafePath{}.Allows(path) || TrashBin{}.Holds(path) || source.rules.IgnoresPath(path) || source.unreadable(path)
}

func (source planSource) unreadable(path string) bool {
	return slices.ContainsFunc(source.scan.Unreadable, func(place string) bool {
		return strings.HasPrefix(path+"/", place+"/")
	})
}

func (planSource) clashes(known []string) []string {
	groups := map[string][]string{}
	for _, path := range known {
		groups[strings.ToLower(path)] = append(groups[strings.ToLower(path)], path)
	}
	maps.DeleteFunc(groups, func(_ string, group []string) bool {
		return len(group) < 2
	})
	return slices.Sorted(slices.Values(slices.Concat(slices.Collect(maps.Values(groups))...)))
}

func (source planSource) stepFor(path string) passStep {
	step := passStep{path: path}
	step.local, step.hasLocal = source.scan.Files[path]
	step.remote, step.hasRemote = source.objects[path]
	step.synced, step.hasSynced = source.record[path]
	return step
}

func (planSource) needed(steps []passStep, clashes []string) []passStep {
	return slices.DeleteFunc(steps, func(step passStep) bool {
		_, clashing := slices.BinarySearch(clashes, step.path)
		return clashing || step.action() == stepAction{}.nothing()
	})
}
