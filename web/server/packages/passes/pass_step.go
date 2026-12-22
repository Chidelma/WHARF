package passes

import "wharf/remote"

type passStep struct {
	path      string
	local     LocalFile
	remote    remote.StoredObject
	synced    SyncedFile
	hasLocal  bool
	hasRemote bool
	hasSynced bool
}

func (step passStep) action() string {
	switch {
	case !step.hasLocal && !step.hasRemote:
		return stepAction{}.forget()
	case !step.hasLocal:
		return stepAction{}.trash()
	case step.onlyRemoteDiffers():
		return stepAction{}.compare()
	case step.unchanged():
		return stepAction{}.nothing()
	}
	return stepAction{}.upload()
}

func (step passStep) onlyRemoteDiffers() bool {
	return step.hasRemote && (!step.hasSynced || (step.synced.Local == step.local && step.synced.Remote != step.remote))
}

func (step passStep) unchanged() bool {
	return step.hasSynced && step.hasRemote && step.synced == SyncedFile{Local: step.local, Remote: step.remote}
}
