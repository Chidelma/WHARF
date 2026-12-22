import "wharf/mirrors"

// @Schedule({"fixedDelaySeconds":5,"initialDelaySeconds":10})
type Handler struct{}

// @StartsJob("mirror")
func (worker *Handler) POST() (*MirrorRun, error) {
	schedule, err := mirrors.OpenTurnSchedule()
	if err != nil {
		return nil, err
	}
	id, err := schedule.Next()
	return worker.run(id), err
}

func (worker *Handler) run(id string) *MirrorRun {
	if id == "" {
		return nil
	}
	return &MirrorRun{Id: id}
}
