package passes

import (
	"context"
	"sync"

	"wharf/remote"
)

type passDesk struct {
	runner stepRunner
	record RecordFile
	files  map[string]SyncedFile
	report *PassReport
}

func (passDesk) parallel() int {
	return 4
}

func (passDesk) saveEvery() int {
	return 200
}

func (desk passDesk) workAll(waiting context.Context, steps []passStep) error {
	going, stop := context.WithCancel(waiting)
	defer stop()
	results := desk.results(desk.feed(going, steps))
	finished := 0
	var broken error
	for result := range results {
		result.apply(desk.files)
		desk.report.add(result)
		finished++
		broken = desk.savedNowAndThen(broken, finished)
		desk.stopWhen(broken, stop)
	}
	return desk.firstOf([]error{broken, desk.record.Save(desk.files), waiting.Err()})
}

func (passDesk) feed(waiting context.Context, steps []passStep) <-chan passStep {
	queue := make(chan passStep)
	go func() {
		defer close(queue)
		for index := 0; index < len(steps) && waiting.Err() == nil; index++ {
			queue <- steps[index]
		}
	}()
	return queue
}

func (desk passDesk) results(queue <-chan passStep) <-chan stepResult {
	results := make(chan stepResult)
	workers := sync.WaitGroup{}
	for range desk.parallel() {
		workers.Go(func() { desk.workOff(queue, results) })
	}
	go func() {
		workers.Wait()
		close(results)
	}()
	return results
}

func (desk passDesk) workOff(queue <-chan passStep, results chan<- stepResult) {
	for step := range queue {
		results <- desk.runner.run(step)
	}
}

func (desk passDesk) savedNowAndThen(broken error, finished int) error {
	if broken == nil && finished%desk.saveEvery() == 0 {
		return desk.record.Save(desk.files)
	}
	return broken
}

func (passDesk) stopWhen(broken error, stop context.CancelFunc) {
	if broken != nil {
		stop()
	}
}

func (desk passDesk) purge(waiting context.Context, objects map[string]remote.StoredObject) {
	for path := range objects {
		if waiting.Err() == nil && desk.runner.bin.Expired(path) {
			desk.report.addPurge(path, desk.runner.files.Delete(path))
		}
	}
}

func (passDesk) firstOf(failures []error) error {
	for _, failure := range failures {
		if failure != nil {
			return failure
		}
	}
	return nil
}
